// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_polynomial::IntegerPolynomial;
use crate::integer_polynomial::arithmetic::mul_dispatch::{TinyKernel, tiny_kernel};
use crate::integer_vector::IntegerVector;
use crate::integer_vector::arithmetic::max_bits::vec_max_bits;
use crate::mag::Mag;
use crate::natural::Natural;
use crate::natural::number_theory::factorial::FAC_DSC_THRESHOLD;
use crate::natural::number_theory::gcd::half_gcd::HalfGcdMatrix1;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_vector::NaturalVector;
use crate::platform::{Limb, ODD_DOUBLEFACTORIAL_TABLE_LIMIT};
use crate::test_util::generators::common::{
    integer_integer_natural_triple_rm, integer_integer_triple_1_2_rm, integer_natural_pair_rm,
    integer_nrm, integer_pair_1_nrm, integer_pair_1_rm, integer_pair_nm, integer_pair_nrm,
    integer_pair_rm, integer_rm, integer_triple_1_rm, integer_vec_nrm,
    natural_natural_triple_1_2_rm, natural_nrm, natural_pair_1_nm, natural_pair_1_nrm,
    natural_pair_1_rm, natural_pair_nm, natural_pair_nrm, natural_pair_rm, natural_rm,
    natural_triple_1_rm, natural_triple_nrm, natural_triple_rm, natural_vec_nrm,
};
use crate::test_util::generators::exhaustive::*;
use crate::test_util::generators::random::*;
use crate::test_util::generators::special_random::*;
use crate::test_util::natural::number_theory::gcd::OwnedHalfGcdMatrix;
use malachite_base::foer_sequences::FoerSequence;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::from::UnsignedFromFloatError;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::traits::{ConvertibleFrom, ExactFrom, SaturatingFrom};
use malachite_base::rounding_modes::RoundingMode;
use malachite_base::test_util::generators::common::Generator;
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use malachite_base::unsigned_vector::UnsignedVector;
use malachite_base::vecs::exhaustive::lex_ordered_unique_vecs;
use num::{BigInt, BigUint};
use std::cmp::{Ordering, min};
use std::ops::{Shl, Shr};

// -- GaussianInteger --

// All `NaturalPolynomial`s. All `(NaturalPolynomial, u64)` pairs, where the `u64` is a small
// coefficient index.
pub fn natural_polynomial_unsigned_pair_gen_var_1() -> Generator<(NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_1,
        &random_natural_polynomial_unsigned_pair_gen_var_1,
        &special_random_natural_polynomial_unsigned_pair_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, u64)` where both `u64`s are small and the first is no greater than
// the second.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_5()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_5,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_5,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_5,
    )
}

// All `(NaturalPolynomial, u64)` where the `u64` is positive and small, and every exponent at which
// the polynomial has a nonzero coefficient is a multiple of the `u64`.
pub fn natural_polynomial_unsigned_pair_gen_var_2() -> Generator<(NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_2,
        &random_natural_polynomial_unsigned_pair_gen_var_2,
        &special_random_natural_polynomial_unsigned_pair_gen_var_2,
    )
}

// All `(NaturalPolynomial, T)` where `T` is unsigned and small.
pub fn natural_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, T)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_3,
        &random_natural_polynomial_unsigned_pair_gen_var_3,
        &special_random_natural_polynomial_unsigned_pair_gen_var_3,
    )
}

// All `(NaturalPolynomial, u64)` where the `u64` is positive and at least the number of significant
// bits of the polynomial's height, so that every coefficient fits in a field of that many bits.
pub fn natural_polynomial_unsigned_pair_gen_var_4() -> Generator<(NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_4,
        &random_natural_polynomial_unsigned_pair_gen_var_4,
        &special_random_natural_polynomial_unsigned_pair_gen_var_4,
    )
}

// All `(NaturalPolynomial, u64)` where the `u64` is at most 148.
pub fn natural_polynomial_unsigned_pair_gen_var_5() -> Generator<(NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_5,
        &random_natural_polynomial_unsigned_pair_gen_var_5,
        &special_random_natural_polynomial_unsigned_pair_gen_var_5,
    )
}

// All `(NaturalPolynomial, u64)` where the polynomial has length 2 and the `u64` is at most 148.
pub fn natural_polynomial_unsigned_pair_gen_var_6() -> Generator<(NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen_var_6,
        &random_natural_polynomial_unsigned_pair_gen_var_6,
        &special_random_natural_polynomial_unsigned_pair_gen_var_6,
    )
}

// All `(NaturalPolynomial, u64, u64)` where both `u64`s are small.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_3()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_3,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_3,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_3,
    )
}

pub fn integer_polynomial_unsigned_pair_gen_var_1() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_1,
        &random_integer_polynomial_unsigned_pair_gen_var_1,
        &special_random_integer_polynomial_unsigned_pair_gen_var_1,
    )
}

// All `(IntegerPolynomial, u64, u64)` where both `u64`s are small and the first is no greater than
// the second.
pub fn integer_polynomial_unsigned_unsigned_triple_gen_var_3()
-> Generator<(IntegerPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_3,
        &random_integer_polynomial_unsigned_unsigned_triple_gen_var_3,
        &special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(IntegerPolynomial, u64)` where the `u64` is positive and small, and every exponent at which
// the polynomial has a nonzero coefficient is a multiple of the `u64`.
pub fn integer_polynomial_unsigned_pair_gen_var_2() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_2,
        &random_integer_polynomial_unsigned_pair_gen_var_2,
        &special_random_integer_polynomial_unsigned_pair_gen_var_2,
    )
}

// All `(IntegerPolynomial, T)` where `T` is unsigned and small.
pub fn integer_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(IntegerPolynomial, T)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_3,
        &random_integer_polynomial_unsigned_pair_gen_var_3,
        &special_random_integer_polynomial_unsigned_pair_gen_var_3,
    )
}

// All `(IntegerPolynomial, u64)` where the `u64` is greater than the number of significant bits of
// the polynomial's height, so that every coefficient fits in a signed field of that many bits.
pub fn integer_polynomial_unsigned_pair_gen_var_4() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_4,
        &random_integer_polynomial_unsigned_pair_gen_var_4,
        &special_random_integer_polynomial_unsigned_pair_gen_var_4,
    )
}

// All `(IntegerPolynomial, u64)` where the `u64` is at most 148.
pub fn integer_polynomial_unsigned_pair_gen_var_5() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_5,
        &random_integer_polynomial_unsigned_pair_gen_var_5,
        &special_random_integer_polynomial_unsigned_pair_gen_var_5,
    )
}

// All `(IntegerPolynomial, u64)` where the polynomial has length 2 and the `u64` is at most 148.
pub fn integer_polynomial_unsigned_pair_gen_var_6() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_6,
        &random_integer_polynomial_unsigned_pair_gen_var_6,
        &special_random_integer_polynomial_unsigned_pair_gen_var_6,
    )
}

// All `(IntegerPolynomial, u64)` where the constant coefficient of the polynomial is 1 or -1 and
// the `u64` is at most 19.
pub fn integer_polynomial_unsigned_pair_gen_var_7() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_7,
        &random_integer_polynomial_unsigned_pair_gen_var_7,
        &special_random_integer_polynomial_unsigned_pair_gen_var_7,
    )
}

// All `(IntegerPolynomial, u64, u64)` where the last `u64` is positive and the first is less than
// it. The coefficients are arbitrary.
pub fn integer_polynomial_unsigned_unsigned_triple_gen_var_1()
-> Generator<(IntegerPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_1,
        &random_integer_polynomial_unsigned_unsigned_triple_gen_var_1,
        &special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(IntegerPolynomial, u64, u64)` where both `u64`s are small.
pub fn integer_polynomial_unsigned_unsigned_triple_gen_var_2()
-> Generator<(IntegerPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_unsigned_triple_gen_var_2,
        &random_integer_polynomial_unsigned_unsigned_triple_gen_var_2,
        &special_random_integer_polynomial_unsigned_unsigned_triple_gen_var_2,
    )
}

pub fn natural_polynomial_gen() -> Generator<NaturalPolynomial> {
    Generator::new(
        &exhaustive_natural_polynomial_gen,
        &random_natural_polynomial_gen,
        &special_random_natural_polynomial_gen,
    )
}

pub fn natural_polynomial_pair_gen() -> Generator<(NaturalPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_gen,
        &random_natural_polynomial_pair_gen,
        &special_random_natural_polynomial_pair_gen,
    )
}

// All pairs of `NaturalPolynomial`s where the first has degree at least 4 and the second has degree
// at least 2.
pub fn natural_polynomial_pair_gen_var_1() -> Generator<(NaturalPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_gen_var_1,
        &random_natural_polynomial_pair_gen_var_1,
        &special_random_natural_polynomial_pair_gen_var_1,
    )
}

// All pairs of `NaturalPolynomial`s where the first has degree at least 4 and the second has degree
// 1.
pub fn natural_polynomial_pair_gen_var_2() -> Generator<(NaturalPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_gen_var_2,
        &random_natural_polynomial_pair_gen_var_2,
        &special_random_natural_polynomial_pair_gen_var_2,
    )
}

pub fn natural_polynomial_triple_gen()
-> Generator<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_natural_polynomial_triple_gen,
        &random_natural_polynomial_triple_gen,
        &special_random_natural_polynomial_triple_gen,
    )
}

pub fn natural_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, T)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_pair_gen,
        &random_natural_polynomial_unsigned_pair_gen,
        &special_random_natural_polynomial_unsigned_pair_gen,
    )
}

pub fn natural_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, UnsignedPolynomial<T>)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_polynomial_pair_gen,
        &random_natural_polynomial_unsigned_polynomial_pair_gen,
        &special_random_natural_polynomial_unsigned_polynomial_pair_gen,
    )
}

// All `(NaturalPolynomial, UnsignedPolynomial<T>, u64)` where the `u64` is a small length.
pub fn natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, UnsignedPolynomial<T>, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &random_natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn natural_polynomial_natural_pair_gen() -> Generator<(NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_pair_gen,
        &random_natural_polynomial_natural_pair_gen,
        &special_random_natural_polynomial_natural_pair_gen,
    )
}

pub fn natural_polynomial_natural_natural_triple_gen()
-> Generator<(NaturalPolynomial, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_triple_gen,
        &random_natural_polynomial_natural_natural_triple_gen,
        &special_random_natural_polynomial_natural_natural_triple_gen,
    )
}

// The `Natural` is positive.
pub fn natural_polynomial_natural_pair_gen_var_1() -> Generator<(NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_pair_gen_var_1,
        &random_natural_polynomial_natural_pair_gen_var_1,
        &special_random_natural_polynomial_natural_pair_gen_var_1,
    )
}

// The `NaturalPolynomial` has degree at least 50: long enough for evaluation to take the
// divide-and- conquer path when the `Natural` has more than one limb.
pub fn natural_polynomial_natural_pair_gen_var_2() -> Generator<(NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_pair_gen_var_2,
        &random_natural_polynomial_natural_pair_gen_var_2,
        &special_random_natural_polynomial_natural_pair_gen_var_2,
    )
}

// The `Natural` is at most 3, so that shifts by 0 and 1, which take their own paths, are common.
pub fn natural_polynomial_natural_pair_gen_var_3() -> Generator<(NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_pair_gen_var_3,
        &random_natural_polynomial_natural_pair_gen_var_3,
        &special_random_natural_polynomial_natural_pair_gen_var_3,
    )
}

// All `(NaturalPolynomial, Natural)` where the `Natural` is prime and the coefficients of the
// polynomial are less than it. The large primes are those of `LARGE_PRIMES`.
pub fn natural_polynomial_natural_pair_gen_var_4() -> Generator<(NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_pair_gen_var_4,
        &random_natural_polynomial_natural_pair_gen_var_4,
        &special_random_natural_polynomial_natural_pair_gen_var_4,
    )
}

// All `(NaturalPolynomial, Natural, u64)` where the polynomial's coefficients and the `Natural` are
// less than 2 to the power of the `u64`.
pub fn natural_polynomial_natural_unsigned_triple_gen_var_1()
-> Generator<(NaturalPolynomial, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_1,
        &random_natural_polynomial_natural_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_natural_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, Natural, u64)` where the polynomial's coefficients and the `Natural` are
// less than 2 to the power of the `u64`, and the polynomial has degree at least 50.
pub fn natural_polynomial_natural_unsigned_triple_gen_var_2()
-> Generator<(NaturalPolynomial, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_2,
        &random_natural_polynomial_natural_unsigned_triple_gen_var_2,
        &special_random_natural_polynomial_natural_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalPolynomial, Natural, u64)` where the polynomial's coefficients and the `Natural` are
// less than 2 to the power of the `u64`, and the `Natural` is at most 3.
pub fn natural_polynomial_natural_unsigned_triple_gen_var_3()
-> Generator<(NaturalPolynomial, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_unsigned_triple_gen_var_3,
        &random_natural_polynomial_natural_unsigned_triple_gen_var_3,
        &special_random_natural_polynomial_natural_unsigned_triple_gen_var_3,
    )
}

// All `(NaturalPolynomial, Natural, Natural, u64)` where the polynomial's coefficients and both
// `Natural`s are less than 2 to the power of the `u64`.
pub fn natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_natural_natural_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, T, u64)` where the polynomial's coefficients are less than 2 to the
// power of the `u64`, and the `T` is small and unsigned.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, T, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_1,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, u64)` where the polynomial's coefficients are less than 2 to the
// power of the last `u64`, and the first `u64` is small.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_4()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_4,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_4,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_4,
    )
}

// All `(NaturalPolynomial, u64, u64, u64)` where the polynomial's coefficients are less than 2 to
// the power of the last `u64`, and the other `u64`s are small.
pub fn natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, u64, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_unsigned_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of both polynomials are
// less than 2 to the power of the `u64`. The random polynomials are reduced from arbitrary ones, so
// sums often wrap around and leading coefficients often cancel.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64)` where the `u64` is a small length.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64, u64)` where the `u64`s satisfy `low <= high <=
// 19`.
pub fn natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_natural_polynomial_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_3,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_4,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of both polynomials are
// less than 2 to the power of the `u64`, and the second polynomial is nonzero with an odd leading
// coefficient.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_5,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of both polynomials are
// less than 2 to the power of the `u64`, and the second polynomial is nonzero with an odd leading
// coefficient and divides the first.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_6,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of both polynomials are
// less than 2 to the power of the `u64`, and the second polynomial is non-constant with an odd
// leading coefficient and divides the first.
pub fn natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7,
        &random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7,
        &special_random_natural_polynomial_natural_polynomial_unsigned_triple_gen_var_7,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64, u64)` where the first `u64` is a small length
// and the coefficients of both polynomials are less than 2 to the power of the second `u64`. The
// random polynomials are reduced from arbitrary ones, so sums often wrap around.
pub fn natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64, u64)` where the first `u64` is a small length,
// the coefficients of both polynomials are less than 2 to the power of the second `u64`, and the
// second polynomial has constant coefficient 0.
pub fn natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2,
        &random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2,
        &special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2,
    )
}

// Like `natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_2`, but with lengths up to
// 1000.
pub fn natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3,
        &random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3,
        &special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_3,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64, Natural)` where the `u64` is a small length, the
// `Natural` is positive, and the coefficients of both polynomials are less than it. The random
// polynomials are reduced from arbitrary ones, so sums often wrap around.
pub fn natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1,
        &random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, u64, Natural)` where the `u64` is a small length, the
// `Natural` is positive, the coefficients of both polynomials are less than it, and the second
// polynomial has constant coefficient 0.
pub fn natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2,
        &random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2,
        &special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2,
    )
}

// Like `natural_polynomial_pair_unsigned_natural_quadruple_gen_var_2`, but with lengths up to 1000.
pub fn natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3,
        &random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3,
        &special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_3,
    )
}

// Like `natural_polynomial_pair_unsigned_natural_quadruple_gen_var_1`, but where the constant
// coefficient of the second polynomial is coprime to the `Natural`.
pub fn natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4,
        &random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4,
        &special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4,
    )
}

// Like `natural_polynomial_pair_unsigned_natural_quadruple_gen_var_4`, but with lengths up to 1000.
pub fn natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5,
        &random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5,
        &special_random_natural_polynomial_pair_unsigned_natural_quadruple_gen_var_5,
    )
}

// Like `natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_1`, but where the constant
// coefficient of the second polynomial is odd, unless the second `u64` is 0.
pub fn natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4,
        &random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4,
        &special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4,
    )
}

// Like `natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_4`, but with lengths up to
// 1000.
pub fn natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5()
-> Generator<(NaturalPolynomial, NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5,
        &random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5,
        &special_random_natural_polynomial_pair_unsigned_unsigned_quadruple_gen_var_5,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is positive and the
// coefficients of both polynomials are less than it. The random polynomials are reduced from
// arbitrary ones, so sums often wrap around and leading coefficients often cancel.
pub fn natural_polynomial_natural_polynomial_natural_triple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_1,
        &random_natural_polynomial_natural_polynomial_natural_triple_gen_var_1,
        &special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is positive, the
// coefficients of both polynomials are less than it, and the second polynomial is nonzero with a
// leading coefficient coprime to the `Natural`.
pub fn natural_polynomial_natural_polynomial_natural_triple_gen_var_2()
-> Generator<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_2,
        &random_natural_polynomial_natural_polynomial_natural_triple_gen_var_2,
        &special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_2,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is positive, the
// coefficients of both polynomials are less than it, and the second polynomial is nonzero with a
// leading coefficient coprime to the `Natural` and divides the first.
pub fn natural_polynomial_natural_polynomial_natural_triple_gen_var_3()
-> Generator<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_3,
        &random_natural_polynomial_natural_polynomial_natural_triple_gen_var_3,
        &special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_3,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is positive, the
// coefficients of both polynomials are less than it, and the second polynomial is non-constant with
// a leading coefficient coprime to the `Natural` and divides the first.
pub fn natural_polynomial_natural_polynomial_natural_triple_gen_var_4()
-> Generator<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_4,
        &random_natural_polynomial_natural_polynomial_natural_triple_gen_var_4,
        &special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_4,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is prime and the
// coefficients of both polynomials are less than it. The large primes are those of `LARGE_PRIMES`.
// In the random modes, both polynomials are multiplied by a common random factor, so that their
// GCDs are often nontrivial.
pub fn natural_polynomial_natural_polynomial_natural_triple_gen_var_5()
-> Generator<(NaturalPolynomial, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_polynomial_natural_triple_gen_var_5,
        &random_natural_polynomial_natural_polynomial_natural_triple_gen_var_5,
        &special_random_natural_polynomial_natural_polynomial_natural_triple_gen_var_5,
    )
}

// All `(NaturalPolynomial, Natural, Natural)` where the polynomial's coefficients and the first
// `Natural` are less than the second `Natural`.
pub fn natural_polynomial_natural_natural_triple_gen_var_1()
-> Generator<(NaturalPolynomial, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_triple_gen_var_1,
        &random_natural_polynomial_natural_natural_triple_gen_var_1,
        &special_random_natural_polynomial_natural_natural_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, Natural, Natural)` where the polynomial's coefficients and the first
// `Natural` are less than the second `Natural`, and the polynomial has degree at least 50.
pub fn natural_polynomial_natural_natural_triple_gen_var_2()
-> Generator<(NaturalPolynomial, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_triple_gen_var_2,
        &random_natural_polynomial_natural_natural_triple_gen_var_2,
        &special_random_natural_polynomial_natural_natural_triple_gen_var_2,
    )
}

// All `(NaturalPolynomial, Natural, Natural)` where the polynomial's coefficients and the first
// `Natural` are less than the second `Natural`, and the first `Natural` is at most 3.
pub fn natural_polynomial_natural_natural_triple_gen_var_3()
-> Generator<(NaturalPolynomial, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_triple_gen_var_3,
        &random_natural_polynomial_natural_natural_triple_gen_var_3,
        &special_random_natural_polynomial_natural_natural_triple_gen_var_3,
    )
}

// All `(NaturalPolynomial, Natural, Natural, Natural)` where the polynomial's coefficients and the
// first two `Natural`s are less than the third `Natural`.
pub fn natural_polynomial_natural_natural_natural_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_natural_natural_quadruple_gen_var_1,
        &random_natural_polynomial_natural_natural_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_natural_natural_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, T, Natural)` where the polynomial's coefficients are less than the
// `Natural`, and the `T` is small and unsigned.
pub fn natural_polynomial_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalPolynomial, T, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_1,
        &random_natural_polynomial_unsigned_natural_triple_gen_var_1,
        &special_random_natural_polynomial_unsigned_natural_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, Natural)` where the polynomial's coefficients are less than the
// `Natural`, and the `u64` is small.
pub fn natural_polynomial_unsigned_natural_triple_gen_var_3()
-> Generator<(NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_3,
        &random_natural_polynomial_unsigned_natural_triple_gen_var_3,
        &special_random_natural_polynomial_unsigned_natural_triple_gen_var_3,
    )
}

// Like `natural_polynomial_unsigned_natural_triple_gen_var_3`, but with the `u64` at most 1000.
pub fn natural_polynomial_unsigned_natural_triple_gen_var_4()
-> Generator<(NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_4,
        &random_natural_polynomial_unsigned_natural_triple_gen_var_4,
        &special_random_natural_polynomial_unsigned_natural_triple_gen_var_4,
    )
}

// Like `natural_polynomial_unsigned_unsigned_triple_gen_var_4`, but with the first `u64` at most
// 1000.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_6()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_6,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_6,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_6,
    )
}

// All `(NaturalPolynomial, u64, u64, Natural)` where the polynomial's coefficients are less than
// the `Natural`, and the `u64`s are small.
pub fn natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, u64, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1,
        &random_natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_unsigned_unsigned_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, Natural)` where the polynomial's coefficients are less than the
// `Natural`, and the `u64` is at most 7.
pub fn natural_polynomial_unsigned_natural_triple_gen_var_2()
-> Generator<(NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_2,
        &random_natural_polynomial_unsigned_natural_triple_gen_var_2,
        &special_random_natural_polynomial_unsigned_natural_triple_gen_var_2,
    )
}

// All `(NaturalPolynomial, u64, u64)` where the polynomial's coefficients are less than 2 to the
// power of the second `u64`, and the first `u64` is at most 7.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_2()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_2,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_2,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_2,
    )
}

pub fn natural_polynomial_natural_vec_pair_gen() -> Generator<(NaturalPolynomial, Vec<Natural>)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_vec_pair_gen,
        &random_natural_polynomial_natural_vec_pair_gen,
        &special_random_natural_polynomial_natural_vec_pair_gen,
    )
}

// All `(NaturalPolynomial, Vec<Natural>, Natural)` where the last `Natural` is greater than every
// coefficient and every value in the `Vec`.
pub fn natural_polynomial_natural_vec_natural_triple_gen_var_1()
-> Generator<(NaturalPolynomial, Vec<Natural>, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_vec_natural_triple_gen_var_1,
        &random_natural_polynomial_natural_vec_natural_triple_gen_var_1,
        &special_random_natural_polynomial_natural_vec_natural_triple_gen_var_1,
    )
}

// All `(NaturalPolynomial, Vec<Natural>, u64)` where the polynomial's coefficients and the values
// in the `Vec` are less than 2 to the power of the `u64`.
pub fn natural_polynomial_natural_vec_unsigned_triple_gen_var_1()
-> Generator<(NaturalPolynomial, Vec<Natural>, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_vec_unsigned_triple_gen_var_1,
        &random_natural_polynomial_natural_vec_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_natural_vec_unsigned_triple_gen_var_1,
    )
}

pub fn natural_polynomial_gaussian_integer_pair_gen()
-> Generator<(NaturalPolynomial, GaussianInteger)> {
    Generator::new(
        &exhaustive_natural_polynomial_gaussian_integer_pair_gen,
        &random_natural_polynomial_gaussian_integer_pair_gen,
        &special_random_natural_polynomial_gaussian_integer_pair_gen,
    )
}

pub fn natural_polynomial_integer_pair_gen() -> Generator<(NaturalPolynomial, Integer)> {
    Generator::new(
        &exhaustive_natural_polynomial_integer_pair_gen,
        &random_natural_polynomial_integer_pair_gen,
        &special_random_natural_polynomial_integer_pair_gen,
    )
}

pub fn integer_polynomial_gen() -> Generator<IntegerPolynomial> {
    Generator::new(
        &exhaustive_integer_polynomial_gen,
        &random_integer_polynomial_gen,
        &special_random_integer_polynomial_gen,
    )
}

pub fn integer_polynomial_pair_gen() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen,
        &random_integer_polynomial_pair_gen,
        &special_random_integer_polynomial_pair_gen,
    )
}

// All pairs of `IntegerPolynomial`s where the first has degree at least 4 and the second has degree
// at least 2.
pub fn integer_polynomial_pair_gen_var_1() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_1,
        &random_integer_polynomial_pair_gen_var_1,
        &special_random_integer_polynomial_pair_gen_var_1,
    )
}

// All pairs of `IntegerPolynomial`s where the first has degree at least 4 and the second has degree
// 1.
pub fn integer_polynomial_pair_gen_var_2() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_2,
        &random_integer_polynomial_pair_gen_var_2,
        &special_random_integer_polynomial_pair_gen_var_2,
    )
}

// All pairs of `IntegerPolynomial`s where the second is nonzero.
pub fn integer_polynomial_pair_gen_var_3() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_3,
        &random_integer_polynomial_pair_gen_var_3,
        &special_random_integer_polynomial_pair_gen_var_3,
    )
}

// All pairs of `IntegerPolynomial`s where the second is nonzero and divides the first.
pub fn integer_polynomial_pair_gen_var_4() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_4,
        &random_integer_polynomial_pair_gen_var_4,
        &special_random_integer_polynomial_pair_gen_var_4,
    )
}

// All pairs of `IntegerPolynomial`s where the second is nonzero, is not 1 or -1, and divides the
// first.
pub fn integer_polynomial_pair_gen_var_5() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_5,
        &random_integer_polynomial_pair_gen_var_5,
        &special_random_integer_polynomial_pair_gen_var_5,
    )
}

// All pairs of `IntegerPolynomial`s where the second has leading coefficient 1 or -1.
pub fn integer_polynomial_pair_gen_var_6() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_6,
        &random_integer_polynomial_pair_gen_var_6,
        &special_random_integer_polynomial_pair_gen_var_6,
    )
}

// All pairs of `IntegerPolynomial`s. In the random modes, both polynomials are multiplied by a
// common random factor, so that their GCDs are often nontrivial.
pub fn integer_polynomial_pair_gen_var_7() -> Generator<(IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_pair_gen_var_7,
        &random_integer_polynomial_pair_gen_var_7,
        &special_random_integer_polynomial_pair_gen_var_7,
    )
}

// All `(IntegerPolynomial, IntegerPolynomial, u64)` where the `u64` is a small length.
pub fn integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
        &random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
        &special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2,
        &random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2,
        &special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_2,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3,
        &random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3,
        &special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_3,
    )
}

// All `(r * q, q, len)` where `r` and `q` are `IntegerPolynomial`s, the constant coefficient of `q`
// is nonzero, and `len` is at most 19.
pub fn integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4,
        &random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4,
        &special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_4,
    )
}

// All `(IntegerPolynomial, IntegerPolynomial, u64)` where the constant coefficient of the second
// polynomial is 1 or -1 and the `u64` is at most 19.
pub fn integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5,
        &random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5,
        &special_random_integer_polynomial_integer_polynomial_unsigned_triple_gen_var_5,
    )
}

// All `(IntegerPolynomial, IntegerPolynomial, u64, u64)` where the `u64`s satisfy `low <= high <=
// 19`.
pub fn integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(IntegerPolynomial, IntegerPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1,
        &random_integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_integer_polynomial_integer_polynomial_unsigned_unsigned_quadruple_gen_var_1,
    )
}

pub fn integer_polynomial_triple_gen()
-> Generator<(IntegerPolynomial, IntegerPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_triple_gen,
        &random_integer_polynomial_triple_gen,
        &special_random_integer_polynomial_triple_gen,
    )
}

pub fn integer_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(IntegerPolynomial, T)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen,
        &random_integer_polynomial_primitive_int_pair_gen,
        &special_random_integer_polynomial_unsigned_pair_gen,
    )
}

pub fn integer_polynomial_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(IntegerPolynomial, T)>
{
    Generator::new(
        &exhaustive_integer_polynomial_signed_pair_gen,
        &random_integer_polynomial_primitive_int_pair_gen,
        &special_random_integer_polynomial_signed_pair_gen,
    )
}

pub fn integer_polynomial_gaussian_integer_pair_gen()
-> Generator<(IntegerPolynomial, GaussianInteger)> {
    Generator::new(
        &exhaustive_integer_polynomial_gaussian_integer_pair_gen,
        &random_integer_polynomial_gaussian_integer_pair_gen,
        &special_random_integer_polynomial_gaussian_integer_pair_gen,
    )
}

pub fn integer_polynomial_integer_pair_gen() -> Generator<(IntegerPolynomial, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_pair_gen,
        &random_integer_polynomial_integer_pair_gen,
        &special_random_integer_polynomial_integer_pair_gen,
    )
}

pub fn integer_polynomial_integer_integer_triple_gen()
-> Generator<(IntegerPolynomial, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_integer_triple_gen,
        &random_integer_polynomial_integer_integer_triple_gen,
        &special_random_integer_polynomial_integer_integer_triple_gen,
    )
}

pub fn integer_polynomial_integer_vec_pair_gen() -> Generator<(IntegerPolynomial, Vec<Integer>)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_vec_pair_gen,
        &random_integer_polynomial_integer_vec_pair_gen,
        &special_random_integer_polynomial_integer_vec_pair_gen,
    )
}

// The `Integer` is nonzero.
pub fn integer_polynomial_integer_pair_gen_var_1() -> Generator<(IntegerPolynomial, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_pair_gen_var_1,
        &random_integer_polynomial_integer_pair_gen_var_1,
        &special_random_integer_polynomial_integer_pair_gen_var_1,
    )
}

// The `IntegerPolynomial` has degree at least 50: long enough for evaluation to take the
// divide-and- conquer path when the `Integer` has more than one limb.
pub fn integer_polynomial_integer_pair_gen_var_2() -> Generator<(IntegerPolynomial, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_pair_gen_var_2,
        &random_integer_polynomial_integer_pair_gen_var_2,
        &special_random_integer_polynomial_integer_pair_gen_var_2,
    )
}

// The `Integer` is nonzero and divides every coefficient of the `IntegerPolynomial`.
pub fn integer_polynomial_integer_pair_gen_var_3() -> Generator<(IntegerPolynomial, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_pair_gen_var_3,
        &random_integer_polynomial_integer_pair_gen_var_3,
        &special_random_integer_polynomial_integer_pair_gen_var_3,
    )
}

// The `Integer` is between -3 and 3, inclusive, so that shifts by 0, 1, and -1, which take their
// own paths, are common.
pub fn integer_polynomial_integer_pair_gen_var_4() -> Generator<(IntegerPolynomial, Integer)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_pair_gen_var_4,
        &random_integer_polynomial_integer_pair_gen_var_4,
        &special_random_integer_polynomial_integer_pair_gen_var_4,
    )
}

pub fn integer_polynomial_natural_pair_gen() -> Generator<(IntegerPolynomial, Natural)> {
    Generator::new(
        &exhaustive_integer_polynomial_natural_pair_gen,
        &random_integer_polynomial_natural_pair_gen,
        &special_random_integer_polynomial_natural_pair_gen,
    )
}

// The `Natural` is positive.
pub fn integer_polynomial_natural_pair_gen_var_1() -> Generator<(IntegerPolynomial, Natural)> {
    Generator::new(
        &exhaustive_integer_polynomial_natural_pair_gen_var_1,
        &random_integer_polynomial_natural_pair_gen_var_1,
        &special_random_integer_polynomial_natural_pair_gen_var_1,
    )
}

pub fn integer_polynomial_natural_polynomial_pair_gen()
-> Generator<(IntegerPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_integer_polynomial_natural_polynomial_pair_gen,
        &random_integer_polynomial_natural_polynomial_pair_gen,
        &special_random_integer_polynomial_natural_polynomial_pair_gen,
    )
}

// All `(IntegerPolynomial, NaturalPolynomial, u64)` where the `u64` is a small length.
pub fn integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> Generator<(IntegerPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &random_integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &special_random_integer_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn integer_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(IntegerPolynomial, UnsignedPolynomial<T>)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_polynomial_pair_gen,
        &random_integer_polynomial_unsigned_polynomial_pair_gen,
        &special_random_integer_polynomial_unsigned_polynomial_pair_gen,
    )
}

// All `(IntegerPolynomial, UnsignedPolynomial<T>, u64)` where the `u64` is a small length.
pub fn integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(IntegerPolynomial, UnsignedPolynomial<T>, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &random_integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &special_random_integer_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn gaussian_integer_gen() -> Generator<GaussianInteger> {
    Generator::new(
        &exhaustive_gaussian_integer_gen,
        &random_gaussian_integer_gen,
        &special_random_gaussian_integer_gen,
    )
}

// All purely real `GaussianInteger`s.
pub fn gaussian_integer_gen_var_1() -> Generator<GaussianInteger> {
    Generator::new(
        &exhaustive_gaussian_integer_gen_var_1,
        &random_gaussian_integer_gen_var_1,
        &special_random_gaussian_integer_gen_var_1,
    )
}

// All purely imaginary `GaussianInteger`s.
pub fn gaussian_integer_gen_var_2() -> Generator<GaussianInteger> {
    Generator::new(
        &exhaustive_gaussian_integer_gen_var_2,
        &random_gaussian_integer_gen_var_2,
        &special_random_gaussian_integer_gen_var_2,
    )
}

// All nonzero `GaussianInteger`s.
pub fn gaussian_integer_gen_var_3() -> Generator<GaussianInteger> {
    Generator::new(
        &exhaustive_gaussian_integer_gen_var_3,
        &random_gaussian_integer_gen_var_3,
        &special_random_gaussian_integer_gen_var_3,
    )
}

// All `GaussianInteger`s that are perfect squares.
pub fn gaussian_integer_gen_var_4() -> Generator<GaussianInteger> {
    Generator::new(
        &exhaustive_gaussian_integer_gen_var_4,
        &random_gaussian_integer_gen_var_4,
        &special_random_gaussian_integer_gen_var_4,
    )
}

pub fn gaussian_integer_pair_gen() -> Generator<(GaussianInteger, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_integer_pair_gen,
        &random_gaussian_integer_pair_gen,
        &special_random_gaussian_integer_pair_gen,
    )
}

// All pairs of `GaussianInteger`s where the first is divisible by the second, and the second is
// nonzero.
pub fn gaussian_integer_pair_gen_var_1() -> Generator<(GaussianInteger, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_integer_pair_gen_var_1,
        &random_gaussian_integer_pair_gen_var_1,
        &special_random_gaussian_integer_pair_gen_var_1,
    )
}

// All pairs of `GaussianInteger`s where the first is divisible by the second, the second is
// nonzero, and the quotient is small.
pub fn gaussian_integer_pair_gen_var_2() -> Generator<(GaussianInteger, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_integer_pair_gen_var_2,
        &random_gaussian_integer_pair_gen_var_2,
        &special_random_gaussian_integer_pair_gen_var_2,
    )
}

// All pairs of `GaussianInteger`s where the second is nonzero.
pub fn gaussian_integer_pair_gen_var_3() -> Generator<(GaussianInteger, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_integer_pair_gen_var_3,
        &random_gaussian_integer_pair_gen_var_3,
        &special_random_gaussian_integer_pair_gen_var_3,
    )
}

pub fn gaussian_integer_triple_gen()
-> Generator<(GaussianInteger, GaussianInteger, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_integer_triple_gen,
        &random_gaussian_integer_triple_gen,
        &special_random_gaussian_integer_triple_gen,
    )
}

pub fn gaussian_integer_quadruple_gen() -> Generator<(
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
    GaussianInteger,
)> {
    Generator::new(
        &exhaustive_gaussian_integer_quadruple_gen,
        &random_gaussian_integer_quadruple_gen,
        &special_random_gaussian_integer_quadruple_gen,
    )
}

// -- (GaussianInteger, Integer) --

pub fn gaussian_integer_integer_pair_gen() -> Generator<(GaussianInteger, Integer)> {
    Generator::new(
        &exhaustive_gaussian_integer_integer_pair_gen,
        &random_gaussian_integer_integer_pair_gen,
        &special_random_gaussian_integer_integer_pair_gen,
    )
}

// -- (GaussianInteger, Natural) --

pub fn gaussian_integer_natural_pair_gen() -> Generator<(GaussianInteger, Natural)> {
    Generator::new(
        &exhaustive_gaussian_integer_natural_pair_gen,
        &random_gaussian_integer_natural_pair_gen,
        &special_random_gaussian_integer_natural_pair_gen,
    )
}

// All `(GaussianInteger, Natural)` pairs where the `Natural` is positive: a numerator and a
// denominator.
pub fn gaussian_integer_natural_pair_gen_var_1() -> Generator<(GaussianInteger, Natural)> {
    Generator::new(
        &exhaustive_gaussian_integer_natural_pair_gen_var_1,
        &random_gaussian_integer_natural_pair_gen_var_1,
        &special_random_gaussian_integer_natural_pair_gen_var_1,
    )
}

// -- (GaussianInteger, PrimitiveFloat) --

pub fn gaussian_integer_primitive_float_pair_gen<T: PrimitiveFloat>()
-> Generator<(GaussianInteger, T)> {
    Generator::new(
        &exhaustive_gaussian_integer_primitive_float_pair_gen,
        &random_gaussian_integer_primitive_float_pair_gen,
        &special_random_gaussian_integer_primitive_float_pair_gen,
    )
}

// -- (GaussianInteger, PrimitiveSigned) --

pub fn gaussian_integer_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(GaussianInteger, T)> {
    Generator::new(
        &exhaustive_gaussian_integer_signed_pair_gen,
        &random_gaussian_integer_primitive_int_pair_gen,
        &special_random_gaussian_integer_signed_pair_gen,
    )
}

// -- (GaussianInteger, PrimitiveUnsigned) --

pub fn gaussian_integer_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(GaussianInteger, T)>
{
    Generator::new(
        &exhaustive_gaussian_integer_unsigned_pair_gen,
        &random_gaussian_integer_primitive_int_pair_gen,
        &special_random_gaussian_integer_unsigned_pair_gen,
    )
}

// All `(GaussianInteger, T)` where `T` is unsigned and small.
pub fn gaussian_integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(GaussianInteger, T)> {
    Generator::new(
        &exhaustive_gaussian_integer_unsigned_pair_gen_var_1,
        &random_gaussian_integer_unsigned_pair_gen_var_1,
        &special_random_gaussian_integer_unsigned_pair_gen_var_1,
    )
}

// All `(GaussianInteger, T)` where `T` is unsigned, small, and positive.
pub fn gaussian_integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(GaussianInteger, T)> {
    Generator::new(
        &exhaustive_gaussian_integer_unsigned_pair_gen_var_2,
        &random_gaussian_integer_unsigned_pair_gen_var_2,
        &special_random_gaussian_integer_unsigned_pair_gen_var_2,
    )
}

// -- Integer --

pub fn integer_gen() -> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen,
        &random_integer_gen,
        &special_random_integer_gen,
    )
}

pub fn integer_gen_rm() -> Generator<(rug::Integer, Integer)> {
    Generator::new(
        &|| integer_rm(exhaustive_integer_gen()),
        &|config| integer_rm(random_integer_gen(config)),
        &|config| integer_rm(special_random_integer_gen(config)),
    )
}

pub fn integer_gen_nrm() -> Generator<(BigInt, rug::Integer, Integer)> {
    Generator::new(
        &|| integer_nrm(exhaustive_integer_gen()),
        &|config| integer_nrm(random_integer_gen(config)),
        &|config| integer_nrm(special_random_integer_gen(config)),
    )
}

// All `Integer`s that are exactly equal to a floating point value of type `T`.
pub fn integer_gen_var_1<T: PrimitiveFloat>() -> Generator<Integer>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Generator::new(
        &exhaustive_integer_gen_var_1::<T>,
        &random_integer_gen_var_1::<T>,
        &special_random_integer_gen_var_1::<T>,
    )
}

// All `Integer`s that are not equal to any floating point value of type `T`.
pub fn integer_gen_var_2<T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat>()
-> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen_var_2::<T>,
        &random_integer_gen_var_2::<T>,
        &special_random_integer_gen_var_8::<T>,
    )
}

// All `Integer`s that are exactly between two adjacent floats of type `T`.
pub fn integer_gen_var_3<T: for<'a> ExactFrom<&'a Natural> + PrimitiveFloat>() -> Generator<Integer>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Generator::new(
        &exhaustive_integer_gen_var_3::<T>,
        &random_integer_gen_var_3::<T>,
        &special_random_integer_gen_var_2::<T>,
    )
}

// All `Integer`s that are natural (non-negative).
pub fn integer_gen_var_4() -> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen_var_4,
        &random_integer_gen_var_4,
        &special_random_integer_gen_var_3,
    )
}

pub fn integer_gen_var_4_rm() -> Generator<(rug::Integer, Integer)> {
    Generator::new(
        &|| integer_rm(exhaustive_integer_gen_var_4()),
        &|config| integer_rm(random_integer_gen_var_4(config)),
        &|config| integer_rm(special_random_integer_gen_var_3(config)),
    )
}

pub fn integer_gen_var_4_nrm() -> Generator<(BigInt, rug::Integer, Integer)> {
    Generator::new(
        &|| integer_nrm(exhaustive_integer_gen_var_4()),
        &|config| integer_nrm(random_integer_gen_var_4(config)),
        &|config| integer_nrm(special_random_integer_gen_var_3(config)),
    )
}

// All `Integer`s that are exactly equal to an unsigned value of type `T`.
pub fn integer_gen_var_5<T: PrimitiveUnsigned>() -> Generator<Integer>
where
    Integer: From<T>,
{
    Generator::new(
        &exhaustive_integer_gen_var_5::<T>,
        &random_integer_gen_var_5::<T>,
        &special_random_integer_gen_var_4::<T>,
    )
}

// All `Integer`s that are exactly equal to a signed value of type `T`.
pub fn integer_gen_var_6<T: PrimitiveSigned>() -> Generator<Integer>
where
    Integer: From<T>,
{
    Generator::new(
        &exhaustive_integer_gen_var_6::<T>,
        &random_integer_gen_var_5::<T>,
        &special_random_integer_gen_var_5::<T>,
    )
}

// All `Integer`s that are negative.
pub fn integer_gen_var_7() -> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen_var_7,
        &random_integer_gen_var_6,
        &special_random_integer_gen_var_6,
    )
}

// All `Integer`s that are nonzero.
pub fn integer_gen_var_8() -> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen_var_8,
        &random_integer_gen_var_7,
        &special_random_integer_gen_var_7,
    )
}

// All odd positive `Integer`s.
pub fn integer_gen_var_9() -> Generator<Integer> {
    Generator::new(
        &exhaustive_integer_gen_var_9,
        &random_integer_gen_var_8,
        &special_random_integer_gen_var_9,
    )
}

// -- (Integer, Integer) --

pub fn integer_pair_gen() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen,
        &random_integer_pair_gen,
        &special_random_integer_pair_gen,
    )
}

pub fn integer_pair_gen_rm() -> Generator<((rug::Integer, rug::Integer), (Integer, Integer))> {
    Generator::new(
        &|| integer_pair_rm(exhaustive_integer_pair_gen()),
        &|config| integer_pair_rm(random_integer_pair_gen(config)),
        &|config| integer_pair_rm(special_random_integer_pair_gen(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_pair_gen_nrm() -> Generator<(
    (BigInt, BigInt),
    (rug::Integer, rug::Integer),
    (Integer, Integer),
)> {
    Generator::new(
        &|| integer_pair_nrm(exhaustive_integer_pair_gen()),
        &|config| integer_pair_nrm(random_integer_pair_gen(config)),
        &|config| integer_pair_nrm(special_random_integer_pair_gen(config)),
    )
}

pub fn integer_pair_gen_nm() -> Generator<((BigInt, BigInt), (Integer, Integer))> {
    Generator::new(
        &|| integer_pair_nm(exhaustive_integer_pair_gen()),
        &|config| integer_pair_nm(random_integer_pair_gen(config)),
        &|config| integer_pair_nm(special_random_integer_pair_gen(config)),
    )
}

// All pairs of `Integer`s where the second `Integer` is nonzero.
pub fn integer_pair_gen_var_1() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_1,
        &random_integer_pair_gen_var_1,
        &special_random_integer_pair_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_pair_gen_var_1_nrm() -> Generator<(
    (BigInt, BigInt),
    (rug::Integer, rug::Integer),
    (Integer, Integer),
)> {
    Generator::new(
        &|| integer_pair_nrm(exhaustive_integer_pair_gen_var_1()),
        &|config| integer_pair_nrm(random_integer_pair_gen_var_1(config)),
        &|config| integer_pair_nrm(special_random_integer_pair_gen_var_1(config)),
    )
}

pub fn integer_pair_gen_var_1_rm() -> Generator<((rug::Integer, rug::Integer), (Integer, Integer))>
{
    Generator::new(
        &|| integer_pair_rm(exhaustive_integer_pair_gen_var_1()),
        &|config| integer_pair_rm(random_integer_pair_gen_var_1(config)),
        &|config| integer_pair_rm(special_random_integer_pair_gen_var_1(config)),
    )
}

// All pairs of `Integer`s where the first `Integer` is divisible by the second, and the second is
// nonzero.
pub fn integer_pair_gen_var_2() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_2,
        &random_integer_pair_gen_var_2,
        &special_random_integer_pair_gen_var_2,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_pair_gen_var_2_nrm() -> Generator<(
    (BigInt, BigInt),
    (rug::Integer, rug::Integer),
    (Integer, Integer),
)> {
    Generator::new(
        &|| integer_pair_nrm(exhaustive_integer_pair_gen_var_2()),
        &|config| integer_pair_nrm(random_integer_pair_gen_var_2(config)),
        &|config| integer_pair_nrm(special_random_integer_pair_gen_var_2(config)),
    )
}

// All pairs of `Integer`s where the first `Integer` is not divisible by the second, and the second
// is nonzero.
pub fn integer_pair_gen_var_3() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_3,
        &random_integer_pair_gen_var_3,
        &special_random_integer_pair_gen_var_3,
    )
}

// All pairs of `Integer`s where the second `Integer` is positive and odd.
pub fn integer_pair_gen_var_4() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_4,
        &random_integer_pair_gen_var_4,
        &special_random_integer_pair_gen_var_4,
    )
}

pub fn integer_pair_gen_var_4_rm() -> Generator<((rug::Integer, rug::Integer), (Integer, Integer))>
{
    Generator::new(
        &|| integer_pair_rm(exhaustive_integer_pair_gen_var_4()),
        &|config| integer_pair_rm(random_integer_pair_gen_var_4(config)),
        &|config| integer_pair_rm(special_random_integer_pair_gen_var_4(config)),
    )
}

// All coprime pairs of `Integer`s.
pub fn integer_pair_gen_var_5() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_5,
        &random_integer_pair_gen_var_5,
        &special_random_integer_pair_gen_var_5,
    )
}

// All coprime pairs of odd positive `Integer`s.
pub fn integer_pair_gen_var_6() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_6,
        &random_integer_pair_gen_var_6,
        &special_random_integer_pair_gen_var_6,
    )
}

// All pairs of `Integer`s where the second `Integer` is small and non-negative.
pub fn integer_pair_gen_var_7() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_7,
        &random_integer_pair_gen_var_7,
        &special_random_integer_pair_gen_var_7,
    )
}

// All `(Integer, Integer)` where the second `Integer` has absolute value greater than 1: a valid
// factor for `Integer::remove_power`.
pub fn integer_pair_gen_var_9() -> Generator<(Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_pair_gen_var_9,
        &random_integer_pair_gen_var_9,
        &special_random_integer_pair_gen_var_9,
    )
}

pub fn integer_pair_gen_var_7_rm() -> Generator<((rug::Integer, u32), (Integer, Integer))> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_integer_pair_gen_var_7()
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
        &|config| {
            Box::new(
                random_integer_pair_gen_var_7(config)
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
        &|config| {
            Box::new(
                special_random_integer_pair_gen_var_7(config)
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
    )
}

// -- (Integer, Integer, Integer) --

pub fn integer_triple_gen() -> Generator<(Integer, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_triple_gen,
        &random_integer_triple_gen,
        &special_random_integer_triple_gen,
    )
}

pub fn integer_quadruple_gen() -> Generator<(Integer, Integer, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_quadruple_gen,
        &random_integer_quadruple_gen,
        &special_random_integer_quadruple_gen,
    )
}

// All triples of natural (non-negative) `Integer`s.
pub fn integer_triple_gen_var_1() -> Generator<(Integer, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_triple_gen_var_1,
        &random_integer_triple_gen_var_1,
        &special_random_integer_triple_gen_var_1,
    )
}

// All triples of `Integer`s where the third `Integer` is positive and odd.
pub fn integer_triple_gen_var_2() -> Generator<(Integer, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_triple_gen_var_2,
        &random_integer_triple_gen_var_2,
        &special_random_integer_triple_gen_var_2,
    )
}

// All triples of `Integer`s where the second and third `Integer`s are positive and odd.
pub fn integer_triple_gen_var_3() -> Generator<(Integer, Integer, Integer)> {
    Generator::new(
        &exhaustive_integer_triple_gen_var_3,
        &random_integer_triple_gen_var_3,
        &special_random_integer_triple_gen_var_3,
    )
}

// -- (Integer, Integer, Integer, PrimitiveUnsigned) --

// All `(Integer, Integer, Integer, T)` where `T` is unsigned and small.
pub fn integer_integer_integer_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Integer, Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_integer_unsigned_quadruple_gen_var_1,
        &random_integer_integer_integer_unsigned_quadruple_gen_var_1,
        &special_random_integer_integer_integer_unsigned_quadruple_gen_var_1,
    )
}

// -- (Integer, Integer, Natural) --

pub fn integer_integer_natural_triple_gen() -> Generator<(Integer, Integer, Natural)> {
    Generator::new(
        &exhaustive_integer_integer_natural_triple_gen,
        &random_integer_integer_natural_triple_gen,
        &special_random_integer_integer_natural_triple_gen,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_integer_natural_triple_gen_rm() -> Generator<(
    (rug::Integer, rug::Integer, rug::Integer),
    (Integer, Integer, Natural),
)> {
    Generator::new(
        &|| integer_integer_natural_triple_rm(exhaustive_integer_integer_natural_triple_gen()),
        &|config| {
            integer_integer_natural_triple_rm(random_integer_integer_natural_triple_gen(config))
        },
        &|config| {
            integer_integer_natural_triple_rm(special_random_integer_integer_natural_triple_gen(
                config,
            ))
        },
    )
}

// All `(Integer, Integer, Natural)` triples where the first `Integer` is equal to the second mod
// the `Natural`.
pub fn integer_integer_natural_triple_gen_var_1() -> Generator<(Integer, Integer, Natural)> {
    Generator::new(
        &exhaustive_integer_integer_natural_triple_gen_var_1,
        &random_integer_integer_natural_triple_gen_var_1,
        &special_random_integer_integer_natural_triple_gen_var_1,
    )
}

// All `(Integer, Integer, Natural)` triples where the first `Integer` is not equal to the second
// mod the `Natural`.
pub fn integer_integer_natural_triple_gen_var_2() -> Generator<(Integer, Integer, Natural)> {
    Generator::new(
        &exhaustive_integer_integer_natural_triple_gen_var_2,
        &random_integer_integer_natural_triple_gen_var_2,
        &special_random_integer_integer_natural_triple_gen_var_2,
    )
}

// -- (Integer, Integer, PrimitiveFloat) --

pub fn integer_integer_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_primitive_float_triple_gen,
        &random_integer_integer_primitive_float_triple_gen,
        &special_random_integer_integer_primitive_float_triple_gen,
    )
}

// -- (Integer, Integer, PrimitiveSigned) --

pub fn integer_integer_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_signed_triple_gen,
        &random_integer_integer_primitive_int_triple_gen,
        &special_random_integer_integer_signed_triple_gen,
    )
}

// -- (Integer, Integer, PrimitiveUnsigned) --

pub fn integer_integer_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> Generator<(Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_unsigned_triple_gen,
        &random_integer_integer_primitive_int_triple_gen,
        &special_random_integer_integer_unsigned_triple_gen,
    )
}

// All `(Integer, Integer, T)` where `T` is unsigned and small.
pub fn integer_integer_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_unsigned_triple_gen_var_1,
        &random_integer_integer_unsigned_triple_gen_var_1,
        &special_random_integer_integer_unsigned_triple_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_integer_unsigned_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, rug::Integer, T), (Integer, Integer, T))> {
    Generator::new(
        &|| integer_integer_triple_1_2_rm(exhaustive_integer_integer_unsigned_triple_gen_var_1()),
        &|config| {
            integer_integer_triple_1_2_rm(random_integer_integer_unsigned_triple_gen_var_1(config))
        },
        &|config| {
            integer_integer_triple_1_2_rm(special_random_integer_integer_unsigned_triple_gen_var_1(
                config,
            ))
        },
    )
}

// All `(Integer, Integer, T)` where `T` is unsigned and small, and the `Integer`s are equal mod 2
// to the power of the `T`.
pub fn integer_integer_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Integer, Integer, T)>
where
    Integer: Shl<T, Output = Integer>,
{
    Generator::new(
        &exhaustive_integer_integer_unsigned_triple_gen_var_2,
        &random_integer_integer_unsigned_triple_gen_var_2,
        &special_random_integer_integer_unsigned_triple_gen_var_2,
    )
}

// All `(Integer, Integer, T)` where `T` is unsigned and small, and the `Integer`s are not equal mod
// 2 to the power of the `T`.
pub fn integer_integer_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(Integer, Integer, T)> {
    Generator::new(
        &exhaustive_integer_integer_unsigned_triple_gen_var_3,
        &random_integer_integer_unsigned_triple_gen_var_3,
        &special_random_integer_integer_unsigned_triple_gen_var_3,
    )
}

// -- (Integer, Integer, RoundingMode) --

// All `(Integer, Integer, RoundingMode)` triples where the second `Integer` is positive and if the
// `RoundingMode` is `Exact`, the first `Integer` is divisible by the second.
pub fn integer_integer_rounding_mode_triple_gen_var_1()
-> Generator<(Integer, Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_integer_rounding_mode_triple_gen_var_1,
        &random_integer_integer_rounding_mode_triple_gen_var_1,
        &special_random_integer_integer_rounding_mode_triple_gen_var_1,
    )
}

// All `(Integer, Integer, RoundingMode)` triples that are a valid input to
// `Integer::round_to_multiple`.
pub fn integer_integer_rounding_mode_triple_gen_var_2()
-> Generator<(Integer, Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_integer_rounding_mode_triple_gen_var_2,
        &random_integer_integer_rounding_mode_triple_gen_var_2,
        &special_random_integer_integer_rounding_mode_triple_gen_var_2,
    )
}

// All `(Integer, Integer, RoundingMode)` triples that are a valid input to
// `Integer::average_round`.
pub fn integer_integer_rounding_mode_triple_gen_var_3()
-> Generator<(Integer, Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_integer_rounding_mode_triple_gen_var_3,
        &random_integer_integer_rounding_mode_triple_gen_var_3,
        &special_random_integer_integer_rounding_mode_triple_gen_var_3,
    )
}

// -- (Integer, Natural) --

pub fn integer_natural_pair_gen() -> Generator<(Integer, Natural)> {
    Generator::new(
        &exhaustive_integer_natural_pair_gen,
        &random_integer_natural_pair_gen,
        &special_random_integer_natural_pair_gen,
    )
}

type T1 = Generator<((rug::Integer, rug::Integer), (Integer, Natural))>;
pub fn integer_natural_pair_gen_rm() -> T1 {
    Generator::new(
        &|| integer_natural_pair_rm(exhaustive_integer_natural_pair_gen()),
        &|config| integer_natural_pair_rm(random_integer_natural_pair_gen(config)),
        &|config| integer_natural_pair_rm(special_random_integer_natural_pair_gen(config)),
    )
}

// -- (Integer, Natural, Natural) --

pub fn integer_natural_natural_triple_gen() -> Generator<(Integer, Natural, Natural)> {
    Generator::new(
        &exhaustive_integer_natural_natural_triple_gen,
        &random_integer_natural_natural_triple_gen,
        &special_random_integer_natural_natural_triple_gen,
    )
}

// -- (Integer, Natural, Natural, Natural) --

// All `(Integer, Natural, Natural, Natural)` that are valid inputs `(r1, m1, r2, m2)` to
// `Integer::balanced_crt`: `r1` is in `[-m1, m1)` and `r2` is reduced modulo `m2`.
pub fn integer_natural_natural_natural_quadruple_gen_var_1()
-> Generator<(Integer, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_integer_natural_natural_natural_quadruple_gen_var_1,
        &random_integer_natural_natural_natural_quadruple_gen_var_1,
        &special_random_integer_natural_natural_natural_quadruple_gen_var_1,
    )
}

// -- (Integer, PrimitiveFloat) --

pub fn integer_primitive_float_pair_gen<T: PrimitiveFloat>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_primitive_float_pair_gen,
        &random_integer_primitive_float_pair_gen,
        &special_random_integer_primitive_float_pair_gen,
    )
}

pub fn integer_primitive_float_pair_gen_rm<T: PrimitiveFloat>()
-> Generator<((rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_rm(exhaustive_integer_primitive_float_pair_gen()),
        &|config| integer_pair_1_rm(random_integer_primitive_float_pair_gen(config)),
        &|config| integer_pair_1_rm(special_random_integer_primitive_float_pair_gen(config)),
    )
}

// -- (Integer, PrimitiveFloat, PrimitiveFloat) --

pub fn integer_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Integer, T, T)> {
    Generator::new(
        &exhaustive_integer_primitive_float_primitive_float_triple_gen,
        &random_integer_primitive_float_primitive_float_triple_gen,
        &special_random_integer_primitive_float_primitive_float_triple_gen,
    )
}

// -- (Integer, PrimitiveSigned) --

pub fn integer_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_signed_pair_gen,
        &random_integer_primitive_int_pair_gen,
        &special_random_integer_signed_pair_gen,
    )
}

pub fn integer_signed_pair_gen_rm<T: PrimitiveSigned>()
-> Generator<((rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_rm(exhaustive_integer_signed_pair_gen()),
        &|config| integer_pair_1_rm(random_integer_primitive_int_pair_gen(config)),
        &|config| integer_pair_1_rm(special_random_integer_signed_pair_gen(config)),
    )
}

// All `(Integer, T)` where `T` is signed and small.
pub fn integer_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_signed_pair_gen_var_1,
        &random_integer_signed_pair_gen_var_1,
        &special_random_integer_signed_pair_gen_var_1,
    )
}

pub fn integer_signed_pair_gen_var_1_rm<T: PrimitiveSigned>()
-> Generator<((rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_rm(exhaustive_integer_signed_pair_gen_var_1()),
        &|config| integer_pair_1_rm(random_integer_signed_pair_gen_var_1(config)),
        &|config| integer_pair_1_rm(special_random_integer_signed_pair_gen_var_1(config)),
    )
}

// -- (Integer, PrimitiveSigned, PrimitiveSigned) --

pub fn integer_signed_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Integer, T, T)> {
    Generator::new(
        &exhaustive_integer_signed_signed_triple_gen,
        &random_integer_primitive_int_primitive_int_triple_gen,
        &special_random_integer_signed_signed_triple_gen,
    )
}

// -- (Integer, PrimitiveSigned, PrimitiveUnsigned) --

// All `(Integer, T, U)` where `T` is signed and small and `U` is unsigned, small, and positive.
pub fn integer_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Integer, T, U)> {
    Generator::new(
        &exhaustive_integer_signed_unsigned_triple_gen_var_1,
        &random_integer_signed_unsigned_triple_gen_var_1,
        &special_random_integer_signed_unsigned_triple_gen_var_1,
    )
}

// -- (Integer, PrimitiveSigned, RoundingMode) --

// All `(Integer, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Integer::shl_round`.
pub fn integer_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Integer, T, RoundingMode)>
where
    Integer: Shr<T, Output = Integer>,
{
    Generator::new(
        &exhaustive_integer_signed_rounding_mode_triple_gen_var_1,
        &random_integer_signed_rounding_mode_triple_gen_var_1,
        &special_random_integer_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(Integer, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Integer::shr_round`.
pub fn integer_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Generator::new(
        &exhaustive_integer_signed_rounding_mode_triple_gen_var_2,
        &random_integer_signed_rounding_mode_triple_gen_var_2,
        &special_random_integer_signed_rounding_mode_triple_gen_var_2,
    )
}

// -- (Integer, PrimitiveUnsigned) --

pub fn integer_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen,
        &random_integer_primitive_int_pair_gen,
        &special_random_integer_unsigned_pair_gen,
    )
}

pub fn integer_unsigned_pair_gen_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_rm(exhaustive_integer_unsigned_pair_gen()),
        &|config| integer_pair_1_rm(random_integer_primitive_int_pair_gen(config)),
        &|config| integer_pair_1_rm(special_random_integer_unsigned_pair_gen(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_unsigned_pair_gen_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigInt, T), (rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_nrm(exhaustive_integer_unsigned_pair_gen()),
        &|config| integer_pair_1_nrm(random_integer_primitive_int_pair_gen(config)),
        &|config| integer_pair_1_nrm(special_random_integer_unsigned_pair_gen(config)),
    )
}

// All `(Integer, T)` where `T` is unsigned and between 2 and 36, inclusive.
pub fn integer_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_1,
        &random_integer_unsigned_pair_gen_var_1,
        &special_random_integer_unsigned_pair_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_unsigned_pair_gen_var_1_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigInt, T), (rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_nrm(exhaustive_integer_unsigned_pair_gen_var_1()),
        &|config| integer_pair_1_nrm(random_integer_unsigned_pair_gen_var_1(config)),
        &|config| integer_pair_1_nrm(special_random_integer_unsigned_pair_gen_var_1(config)),
    )
}

// All `(Integer, T)` where `T` is unsigned and small.
pub fn integer_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_2,
        &random_integer_unsigned_pair_gen_var_2,
        &special_random_integer_unsigned_pair_gen_var_2,
    )
}

pub fn integer_unsigned_pair_gen_var_2_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_rm(exhaustive_integer_unsigned_pair_gen_var_2()),
        &|config| integer_pair_1_rm(random_integer_unsigned_pair_gen_var_2(config)),
        &|config| integer_pair_1_rm(special_random_integer_unsigned_pair_gen_var_2(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_unsigned_pair_gen_var_2_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigInt, T), (rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_nrm(exhaustive_integer_unsigned_pair_gen_var_2()),
        &|config| integer_pair_1_nrm(random_integer_unsigned_pair_gen_var_2(config)),
        &|config| integer_pair_1_nrm(special_random_integer_unsigned_pair_gen_var_2(config)),
    )
}

// All `(Integer, T)` where `T` is unsigned, small, and positive, and either the `Integer` is
// non-negative or the `T` is odd.
pub fn integer_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_3,
        &random_integer_unsigned_pair_gen_var_3,
        &special_random_integer_unsigned_pair_gen_var_3,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_unsigned_pair_gen_var_3_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigInt, T), (rug::Integer, T), (Integer, T))> {
    Generator::new(
        &|| integer_pair_1_nrm(exhaustive_integer_unsigned_pair_gen_var_3()),
        &|config| integer_pair_1_nrm(random_integer_unsigned_pair_gen_var_3(config)),
        &|config| integer_pair_1_nrm(special_random_integer_unsigned_pair_gen_var_3(config)),
    )
}

// All `(Integer, u64)`s where the `T` is unsigned and small, and the `Integer` is divisible by 2 to
// the power of the `T`.
pub fn integer_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_4,
        &random_integer_unsigned_pair_gen_var_4,
        &special_random_integer_unsigned_pair_gen_var_4,
    )
}

// All `(Integer, u64)`s where the `T` is unsigned and small, and the `Integer` is not divisible by
// 2 to the power of the `T`.
pub fn integer_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_5,
        &random_integer_unsigned_pair_gen_var_5,
        &special_random_integer_unsigned_pair_gen_var_5,
    )
}

// All `(Integer, T)` where `T` is unsigned, positive, and small.
pub fn integer_unsigned_pair_gen_var_6<T: PrimitiveUnsigned>() -> Generator<(Integer, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_pair_gen_var_6,
        &random_integer_unsigned_pair_gen_var_6,
        &special_random_integer_unsigned_pair_gen_var_6,
    )
}

// -- (Integer, PrimitiveUnsigned, bool) --

// All `(Integer, T, bool)` where `T` is unsigned and small.
pub fn integer_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, bool)> {
    Generator::new(
        &exhaustive_integer_unsigned_bool_triple_gen_var_1,
        &random_integer_unsigned_bool_triple_gen_var_1,
        &special_random_integer_unsigned_bool_triple_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn integer_unsigned_bool_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T, bool), (Integer, T, bool))> {
    Generator::new(
        &|| integer_triple_1_rm(exhaustive_integer_unsigned_bool_triple_gen_var_1()),
        &|config| integer_triple_1_rm(random_integer_unsigned_bool_triple_gen_var_1(config)),
        &|config| {
            integer_triple_1_rm(special_random_integer_unsigned_bool_triple_gen_var_1(
                config,
            ))
        },
    )
}

// -- (Integer, PrimitiveUnsigned, Natural) --

pub fn integer_unsigned_natural_triple_gen<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, Natural)> {
    Generator::new(
        &exhaustive_integer_unsigned_natural_triple_gen,
        &random_integer_primitive_int_natural_triple_gen,
        &special_random_integer_unsigned_natural_triple_gen,
    )
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn integer_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> Generator<(Integer, T, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_unsigned_triple_gen,
        &random_integer_primitive_int_primitive_int_triple_gen,
        &special_random_integer_unsigned_unsigned_triple_gen,
    )
}

// All `(Integer, T, U)` where `T` and `U` are unsigned, the `T` is between 2 and 36, inclusive, and
// the `U` is small.
pub fn integer_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> Generator<(Integer, T, U)> {
    Generator::new(
        &exhaustive_integer_unsigned_unsigned_triple_gen_var_1,
        &random_integer_unsigned_unsigned_triple_gen_var_1,
        &special_random_integer_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(Integer, T, T)` where `T` is unsigned, both `T`s are small, and the first `T` is less than
// or equal to the second.
pub fn integer_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_unsigned_triple_gen_var_2,
        &random_integer_unsigned_unsigned_triple_gen_var_2,
        &special_random_integer_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(Integer, T, T)` where `T` is unsigned and both `T`s are small.
pub fn integer_unsigned_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, T)> {
    Generator::new(
        &exhaustive_integer_unsigned_unsigned_triple_gen_var_3,
        &random_integer_unsigned_unsigned_triple_gen_var_3,
        &special_random_integer_unsigned_unsigned_triple_gen_var_3,
    )
}

// -- (Integer, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

// All `(Integer, T, T, Natural)` where `T` is unsigned and the first `T` is smaller than the
// second.
pub fn integer_unsigned_unsigned_natural_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, T, Natural)> {
    Generator::new(
        &exhaustive_integer_unsigned_unsigned_natural_quadruple_gen_var_1,
        &random_integer_unsigned_unsigned_natural_triple_gen_var_1,
        &special_random_integer_unsigned_unsigned_natural_quadruple_gen_var_1,
    )
}

// -- (Integer, PrimitiveUnsigned, RoundingMode) --

// All `(Integer, u64, RoundingMode)` where the triple is a valid input to
// `Integer::round_to_multiple_of_power_of_2`.
pub fn integer_unsigned_rounding_mode_triple_gen_var_1() -> Generator<(Integer, u64, RoundingMode)>
{
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_triple_gen_var_1,
        &random_integer_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_integer_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// All `(Integer, T, RoundingMode)` where `T` is unsigned and the triple is a valid input to
// `Integer::shr_round`.
pub fn integer_unsigned_rounding_mode_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, RoundingMode)>
where
    Integer: Shl<T, Output = Integer>,
{
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_triple_gen_var_2,
        &random_integer_unsigned_rounding_mode_triple_gen_var_2,
        &special_random_integer_unsigned_rounding_mode_triple_gen_var_2,
    )
}

// vars 3 and 4 are in malachite-float

// All `(Integer, T, RoundingMode)` where the `T` is small and unsigned.
pub fn integer_unsigned_rounding_mode_triple_gen_var_5<T: PrimitiveUnsigned>()
-> Generator<(Integer, T, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_triple_gen_var_5,
        &random_integer_unsigned_rounding_mode_triple_gen_var_5,
        &special_random_integer_unsigned_rounding_mode_triple_gen_var_5,
    )
}

// -- (Integer, u64, RoundingMode, Ordering) --

// All `(Integer, u64, RoundingMode, Ordering)` that are valid inputs to
// `Integer::shr_round_with_ordering`.
pub fn integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1()
-> Generator<(Integer, u64, RoundingMode, Ordering)> {
    Generator::new(
        &exhaustive_integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
        &random_integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
        &special_random_integer_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
    )
}

// -- (Integer, RoundingMode) --

pub fn integer_rounding_mode_pair_gen() -> Generator<(Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_rounding_mode_pair_gen,
        &random_integer_rounding_mode_pair_gen,
        &special_random_integer_rounding_mode_pair_gen,
    )
}

// All `(Integer, RoundingMode)` pairs that are valid inputs to `T::rounding_from`.
pub fn integer_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Integer> + PrimitiveFloat,
>() -> Generator<(Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_rounding_mode_pair_gen_var_1::<T>,
        &random_integer_rounding_mode_pair_gen_var_1::<T>,
        &special_random_integer_rounding_mode_pair_gen_var_1::<T>,
    )
}

// All `(Integer, RoundingMode)` pairs where the `Integer` is nonzero.
pub fn integer_rounding_mode_pair_gen_var_2() -> Generator<(Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_rounding_mode_pair_gen_var_2,
        &random_integer_rounding_mode_pair_gen_var_2,
        &special_random_integer_rounding_mode_pair_gen_var_2,
    )
}

// -- (Integer, String) --

// All `(Integer, String)` where the `String` is a valid single-conversion `%Z` printf format
// string, for `gmp_format` with an `Integer`.
pub fn integer_string_pair_gen_var_1() -> Generator<(Integer, String)> {
    Generator::new(
        &exhaustive_integer_string_pair_gen_var_1,
        &random_integer_string_pair_gen_var_1,
        &special_random_integer_string_pair_gen_var_1,
    )
}

// -- (Integer, ToSciOptions) --

pub fn integer_to_sci_options_pair_gen() -> Generator<(Integer, ToSciOptions)> {
    Generator::new(
        &exhaustive_integer_to_sci_options_pair_gen,
        &random_integer_to_sci_options_pair_gen,
        &special_random_integer_to_sci_options_pair_gen,
    )
}

// All `(Integer, ToSciOptions)` pairs where the `Integer` can be formatted using the options.
pub fn integer_to_sci_options_pair_gen_var_1() -> Generator<(Integer, ToSciOptions)> {
    Generator::new(
        &exhaustive_integer_to_sci_options_pair_gen_var_1,
        &random_integer_to_sci_options_pair_gen_var_1,
        &special_random_integer_to_sci_options_pair_gen_var_1,
    )
}

// -- (Integer, Vec<bool>) --

// All `(Integer, Vec<bool>)` pairs where the length of the `Vec` is the twos' complement limb count
// of the `Integer`, including sign extension limbs if necessary.
pub fn integer_bool_vec_pair_gen_var_1() -> Generator<(Integer, Vec<bool>)> {
    Generator::new(
        &exhaustive_integer_bool_vec_pair_gen_var_1,
        &random_integer_bool_vec_pair_gen_var_1,
        &special_random_integer_bool_vec_pair_gen_var_1,
    )
}

// All `(Integer, Vec<bool>)` pairs where the length of the `Vec` is the twos' complement bit count
// of the `Integer`, including sign extension bits if necessary.
pub fn integer_bool_vec_pair_gen_var_2() -> Generator<(Integer, Vec<bool>)> {
    Generator::new(
        &exhaustive_integer_bool_vec_pair_gen_var_2,
        &random_integer_bool_vec_pair_gen_var_2,
        &special_random_integer_bool_vec_pair_gen_var_2,
    )
}

// -- Mag --

pub fn mag_gen() -> Generator<Mag> {
    Generator::new(
        &exhaustive_mag_gen,
        &random_mag_gen,
        &special_random_mag_gen,
    )
}

// Zero or at least 1.
pub fn mag_gen_var_1() -> Generator<Mag> {
    Generator::new(
        &exhaustive_mag_gen_var_1,
        &random_mag_gen_var_1,
        &special_random_mag_gen_var_1,
    )
}

// -- (Mag, Mag) --

pub fn mag_pair_gen() -> Generator<(Mag, Mag)> {
    Generator::new(
        &exhaustive_mag_pair_gen,
        &random_mag_pair_gen,
        &special_random_mag_pair_gen,
    )
}

// -- (Mag, Mag, Mag) --

pub fn mag_triple_gen() -> Generator<(Mag, Mag, Mag)> {
    Generator::new(
        &exhaustive_mag_triple_gen,
        &random_mag_triple_gen,
        &special_random_mag_triple_gen,
    )
}

// -- (Mag, PrimitiveUnsigned) --

pub fn mag_unsigned_pair_gen() -> Generator<(Mag, u64)> {
    Generator::new(
        &exhaustive_mag_unsigned_pair_gen,
        &random_mag_unsigned_pair_gen,
        &special_random_mag_unsigned_pair_gen,
    )
}

// The unsigned is positive.
pub fn mag_unsigned_pair_gen_var_1() -> Generator<(Mag, u64)> {
    Generator::new(
        &exhaustive_mag_unsigned_pair_gen_var_1,
        &random_mag_unsigned_pair_gen_var_1,
        &special_random_mag_unsigned_pair_gen_var_1,
    )
}

// -- Natural --

pub fn natural_gen() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen,
        &random_natural_gen,
        &special_random_natural_gen,
    )
}

pub fn natural_gen_rm() -> Generator<(rug::Integer, Natural)> {
    Generator::new(
        &|| natural_rm(exhaustive_natural_gen()),
        &|config| natural_rm(random_natural_gen(config)),
        &|config| natural_rm(special_random_natural_gen(config)),
    )
}

pub fn natural_gen_nrm() -> Generator<(BigUint, rug::Integer, Natural)> {
    Generator::new(
        &|| natural_nrm(exhaustive_natural_gen()),
        &|config| natural_nrm(random_natural_gen(config)),
        &|config| natural_nrm(special_random_natural_gen(config)),
    )
}

// All `Natural`s greater than or equal to 2.
pub fn natural_gen_var_1() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_1,
        &random_natural_gen_var_1,
        &special_random_natural_gen_var_6,
    )
}

// All positive `Natural`s.
pub fn natural_gen_var_2() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_2,
        &random_natural_gen_var_2,
        &special_random_natural_gen_var_1,
    )
}

// All `Natural`s that are exactly equal to a floating point value of type `T`.
pub fn natural_gen_var_3<T: PrimitiveFloat>() -> Generator<Natural>
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Generator::new(
        &exhaustive_natural_gen_var_3::<T>,
        &random_natural_gen_var_3::<T>,
        &special_random_natural_gen_var_2::<T>,
    )
}

// All `Natural`s that are not equal to any floating point value of type `T`.
pub fn natural_gen_var_4<T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat>()
-> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_4::<T>,
        &random_natural_gen_var_4::<T>,
        &special_random_natural_gen_var_7::<T>,
    )
}

type GN = Generator<Natural>;

// All `Natural`s that are exactly between two adjacent floats of type `T`.
pub fn natural_gen_var_5<T: for<'a> ExactFrom<&'a Natural> + PrimitiveFloat>() -> GN
where
    Natural: TryFrom<T, Error = UnsignedFromFloatError>,
{
    Generator::new(
        &exhaustive_natural_gen_var_5::<T>,
        &random_natural_gen_var_5::<T>,
        &special_random_natural_gen_var_3::<T>,
    )
}

// All `Natural`s that are exactly equal to an unsigned value of type `T`.
pub fn natural_gen_var_6<T: PrimitiveUnsigned>() -> Generator<Natural>
where
    Natural: From<T>,
{
    Generator::new(
        &exhaustive_natural_gen_var_6::<T>,
        &random_natural_gen_var_6::<T>,
        &special_random_natural_gen_var_4::<T>,
    )
}

// All `Natural`s that are exactly equal to a signed value of type `T`.
pub fn natural_gen_var_7<T: PrimitiveSigned>() -> Generator<Natural>
where
    Natural: ExactFrom<T>,
{
    Generator::new(
        &exhaustive_natural_gen_var_7::<T>,
        &random_natural_gen_var_7::<T>,
        &special_random_natural_gen_var_5::<T>,
    )
}

// All odd `Natural`s.
pub fn natural_gen_var_8() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_8,
        &random_natural_gen_var_8,
        &special_random_natural_gen_var_8,
    )
}

pub fn natural_gen_var_8_rm() -> Generator<(rug::Integer, Natural)> {
    Generator::new(
        &|| natural_rm(exhaustive_natural_gen_var_8()),
        &|config| natural_rm(random_natural_gen_var_8(config)),
        &|config| natural_rm(special_random_natural_gen_var_8(config)),
    )
}

// All small `Natural`s.
pub fn natural_gen_var_9() -> Generator<Natural> {
    Generator::new_no_special(&exhaustive_natural_gen, &random_natural_gen_var_9)
}

// All odd `Natural`s that are at least $2^{128}$.
pub fn natural_gen_var_11() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_10,
        &random_natural_gen_var_11,
        &special_random_natural_gen_var_10,
    )
}

// All `Natural`s that are probable primes and at least $2^{128}$.
pub fn natural_gen_var_12() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_11,
        &random_natural_gen_var_12,
        &special_random_natural_gen_var_11,
    )
}

// All `Natural`s that are probable primes.
pub fn natural_gen_var_10() -> Generator<Natural> {
    Generator::new(
        &exhaustive_natural_gen_var_9,
        &random_natural_gen_var_10,
        &special_random_natural_gen_var_9,
    )
}

// -- (Natural, bool) --

pub fn natural_bool_pair_gen() -> Generator<(Natural, bool)> {
    Generator::new(
        &exhaustive_natural_bool_pair_gen,
        &random_natural_bool_pair_gen,
        &special_random_natural_bool_pair_gen,
    )
}

// -- (Natural, Integer, Natural) --

pub fn natural_integer_natural_triple_gen() -> Generator<(Natural, Integer, Natural)> {
    Generator::new(
        &exhaustive_natural_integer_natural_triple_gen,
        &random_natural_integer_natural_triple_gen,
        &special_random_natural_integer_natural_triple_gen,
    )
}

// -- (Natural, Natural) --

pub fn natural_pair_gen() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen,
        &random_natural_pair_gen,
        &special_random_natural_pair_gen,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_pair_gen_nrm() -> Generator<(
    (BigUint, BigUint),
    (rug::Integer, rug::Integer),
    (Natural, Natural),
)> {
    Generator::new(
        &|| natural_pair_nrm(exhaustive_natural_pair_gen()),
        &|config| natural_pair_nrm(random_natural_pair_gen(config)),
        &|config| natural_pair_nrm(special_random_natural_pair_gen(config)),
    )
}

pub fn natural_pair_gen_rm() -> Generator<((rug::Integer, rug::Integer), (Natural, Natural))> {
    Generator::new(
        &|| natural_pair_rm(exhaustive_natural_pair_gen()),
        &|config| natural_pair_rm(random_natural_pair_gen(config)),
        &|config| natural_pair_rm(special_random_natural_pair_gen(config)),
    )
}

pub fn natural_pair_gen_nm() -> Generator<((BigUint, BigUint), (Natural, Natural))> {
    Generator::new(
        &|| natural_pair_nm(exhaustive_natural_pair_gen()),
        &|config| natural_pair_nm(random_natural_pair_gen(config)),
        &|config| natural_pair_nm(special_random_natural_pair_gen(config)),
    )
}

// All pairs of `Natural`s where the first `Natural` is large (at least 2^`Limb::WIDTH`) and the
// second is at least 2.
pub fn natural_pair_gen_var_1() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_1,
        &random_natural_pair_gen_var_1,
        &special_random_natural_pair_gen_var_10,
    )
}

// All pairs of `Natural`s where the second `Natural` is at least 2.
pub fn natural_pair_gen_var_2() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_2,
        &random_natural_pair_gen_var_2,
        &special_random_natural_pair_gen_var_1,
    )
}

// All pairs of `Natural`s where the first `Natural` is positive and the second is at least 2.
pub fn natural_pair_gen_var_3() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_3,
        &random_natural_pair_gen_var_3,
        &special_random_natural_pair_gen_var_2,
    )
}

// All pairs of `Natural`s that tend to have large GCDs.
pub fn natural_pair_gen_var_4() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_4,
        &random_natural_pair_gen_var_4,
        &special_random_natural_pair_gen_var_3,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_pair_gen_var_4_nrm() -> Generator<(
    (BigUint, BigUint),
    (rug::Integer, rug::Integer),
    (Natural, Natural),
)> {
    Generator::new(
        &|| natural_pair_nrm(exhaustive_natural_pair_gen_var_4()),
        &|config| natural_pair_nrm(random_natural_pair_gen_var_4(config)),
        &|config| natural_pair_nrm(special_random_natural_pair_gen_var_3(config)),
    )
}

// All pairs of `Natural`s where the second `Natural` is positive.
pub fn natural_pair_gen_var_5() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_5,
        &random_natural_pair_gen_var_5,
        &special_random_natural_pair_gen_var_4,
    )
}

pub fn natural_pair_gen_var_5_rm() -> Generator<((rug::Integer, rug::Integer), (Natural, Natural))>
{
    Generator::new(
        &|| natural_pair_rm(exhaustive_natural_pair_gen_var_5()),
        &|config| natural_pair_rm(random_natural_pair_gen_var_5(config)),
        &|config| natural_pair_rm(special_random_natural_pair_gen_var_4(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_pair_gen_var_5_nrm() -> Generator<(
    (BigUint, BigUint),
    (rug::Integer, rug::Integer),
    (Natural, Natural),
)> {
    Generator::new(
        &|| natural_pair_nrm(exhaustive_natural_pair_gen_var_5()),
        &|config| natural_pair_nrm(random_natural_pair_gen_var_5(config)),
        &|config| natural_pair_nrm(special_random_natural_pair_gen_var_4(config)),
    )
}

// All pairs of `Natural`s where the first `Natural` is divisible by the second, and the second is
// positive.
pub fn natural_pair_gen_var_6() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_6,
        &random_natural_pair_gen_var_6,
        &special_random_natural_pair_gen_var_5,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_pair_gen_var_6_nrm() -> Generator<(
    (BigUint, BigUint),
    (rug::Integer, rug::Integer),
    (Natural, Natural),
)> {
    Generator::new(
        &|| natural_pair_nrm(exhaustive_natural_pair_gen_var_6()),
        &|config| natural_pair_nrm(random_natural_pair_gen_var_6(config)),
        &|config| natural_pair_nrm(special_random_natural_pair_gen_var_5(config)),
    )
}

// All pairs of `Natural`s where the first `Natural` is not divisible by the second, and the second
// is positive.
pub fn natural_pair_gen_var_7() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_7,
        &random_natural_pair_gen_var_7,
        &special_random_natural_pair_gen_var_6,
    )
}

// All pairs of `Natural`s where the first is smaller than the second.
pub fn natural_pair_gen_var_8() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_8,
        &random_natural_pair_gen_var_8,
        &special_random_natural_pair_gen_var_7,
    )
}

// All pairs of positive `Natural`s.
pub fn natural_pair_gen_var_9() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_9,
        &random_natural_pair_gen_var_9,
        &special_random_natural_pair_gen_var_8,
    )
}

// All pairs of `Natural`s where the first is greater than or equal to the second.
pub fn natural_pair_gen_var_10() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_10,
        &random_natural_pair_gen_var_10,
        &special_random_natural_pair_gen_var_9,
    )
}

pub fn natural_pair_gen_var_10_rm() -> Generator<((rug::Integer, rug::Integer), (Natural, Natural))>
{
    Generator::new(
        &|| natural_pair_rm(exhaustive_natural_pair_gen_var_10()),
        &|config| natural_pair_rm(random_natural_pair_gen_var_10(config)),
        &|config| natural_pair_rm(special_random_natural_pair_gen_var_9(config)),
    )
}

pub fn natural_pair_gen_var_10_nrm() -> Generator<(
    (BigUint, BigUint),
    (rug::Integer, rug::Integer),
    (Natural, Natural),
)> {
    Generator::new(
        &|| natural_pair_nrm(exhaustive_natural_pair_gen_var_10()),
        &|config| natural_pair_nrm(random_natural_pair_gen_var_10(config)),
        &|config| natural_pair_nrm(special_random_natural_pair_gen_var_9(config)),
    )
}

// All pairs of positive `Natural`s where the first is smaller than the second.
pub fn natural_pair_gen_var_11() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_11,
        &random_natural_pair_gen_var_11,
        &special_random_natural_pair_gen_var_11,
    )
}

// All pairs of `Natural`s where the second `Natural` is odd.
pub fn natural_pair_gen_var_12() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_12,
        &random_natural_pair_gen_var_12,
        &special_random_natural_pair_gen_var_12,
    )
}

pub fn natural_pair_gen_var_12_rm() -> Generator<((rug::Integer, rug::Integer), (Natural, Natural))>
{
    Generator::new(
        &|| natural_pair_rm(exhaustive_natural_pair_gen_var_12()),
        &|config| natural_pair_rm(random_natural_pair_gen_var_12(config)),
        &|config| natural_pair_rm(special_random_natural_pair_gen_var_12(config)),
    )
}

// All coprime pairs of odd `Natural`s.
pub fn natural_pair_gen_var_13() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_13,
        &random_natural_pair_gen_var_13,
        &special_random_natural_pair_gen_var_13,
    )
}

// All coprime pairs of `Natural`s.
pub fn natural_pair_gen_var_14() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_14,
        &random_natural_pair_gen_var_14,
        &special_random_natural_pair_gen_var_14,
    )
}

// All pairs of `Natural`s where the second `Natural` is small.
pub fn natural_pair_gen_var_15() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_15,
        &random_natural_pair_gen_var_15,
        &special_random_natural_pair_gen_var_15,
    )
}

// All `(Natural, Natural)` where the second `Natural` is greater than 1: a valid factor for
// `Natural::remove_power`.
pub fn natural_pair_gen_var_16() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_16,
        &random_natural_pair_gen_var_16,
        &special_random_natural_pair_gen_var_16,
    )
}

pub fn natural_pair_gen_var_15_rm() -> Generator<((rug::Integer, u32), (Natural, Natural))> {
    Generator::new(
        &|| {
            Box::new(
                exhaustive_natural_pair_gen_var_15()
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
        &|config| {
            Box::new(
                random_natural_pair_gen_var_15(config)
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
        &|config| {
            Box::new(
                special_random_natural_pair_gen_var_15(config)
                    .map(|(x, y)| ((rug::Integer::from(&x), u32::exact_from(&y)), (x, y))),
            )
        },
    )
}

// -- (Natural, Natural, bool) --

// All `(Natural, Natural, bool)` where the second `Natural` is positive.
pub fn natural_natural_bool_triple_gen_var_1() -> Generator<(Natural, Natural, bool)> {
    Generator::new(
        &exhaustive_natural_natural_bool_triple_gen_var_1,
        &random_natural_natural_bool_triple_gen_var_1,
        &special_random_natural_natural_bool_triple_gen_var_1,
    )
}

// -- (Natural, Natural, Natural) --

pub fn natural_triple_gen() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen,
        &random_natural_triple_gen,
        &special_random_natural_triple_gen,
    )
}

pub fn natural_quadruple_gen() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen,
        &random_natural_quadruple_gen,
        &special_random_natural_quadruple_gen,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_triple_gen_rm() -> Generator<(
    (rug::Integer, rug::Integer, rug::Integer),
    (Natural, Natural, Natural),
)> {
    Generator::new(
        &|| natural_triple_rm(exhaustive_natural_triple_gen()),
        &|config| natural_triple_rm(random_natural_triple_gen(config)),
        &|config| natural_triple_rm(special_random_natural_triple_gen(config)),
    )
}

// All triples of `Natural` where the first is equal to the second mod the third.
pub fn natural_triple_gen_var_1() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_1,
        &random_natural_triple_gen_var_1,
        &special_random_natural_triple_gen_var_1,
    )
}

// All triples of `Natural` where the first is not equal to the second mod the third.
pub fn natural_triple_gen_var_2() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_2,
        &random_natural_triple_gen_var_2,
        &special_random_natural_triple_gen_var_2,
    )
}

// All `(Natural, Natural, Natural)` triples `(r1, r2, l)` where `r1` is at most `r2`: valid
// successive-remainder inputs to `extended_gcd_partial`, with an arbitrary bound.
pub fn natural_triple_gen_var_10() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_10,
        &random_natural_triple_gen_var_10,
        &special_random_natural_triple_gen_var_10,
    )
}

// All triples of `Natural`s (n, r, s) with n^(1/3) < s <= n^(1/2), 0 < r < s, and gcd(r, s) = 1:
// inputs to Lenstra's search for a divisor of n congruent to r mod s. In random mode, n is a
// product ab and r is a mod s, so that n usually has such a divisor.
pub fn natural_triple_gen_var_11() -> Generator<(Natural, Natural, Natural)> {
    Generator::new_no_special(
        &exhaustive_natural_triple_gen_var_11,
        &random_natural_triple_gen_var_11,
    )
}

// All triples of `Natural` where the first and second elements each are less than the third.
pub fn natural_triple_gen_var_3() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_3,
        &random_natural_triple_gen_var_3,
        &special_random_natural_triple_gen_var_3,
    )
}

// Builds a prime p with p - 1 smooth from the bits of r, which are read in chunks: 4 bits give a
// width w from 1 to 16, and the next w bits a number, whose next prime (at least 2) becomes a
// factor of p - 1. p - 1 is 2 times the product of the factors; `None` is returned if p is not
// prime.
fn natural_smooth_prime(mut r: Natural) -> Option<Natural> {
    use malachite_base::num::basic::traits::{One, Two};
    use malachite_base::num::conversion::traits::ExactFrom;
    use malachite_base::num::factorization::traits::IsPrime;
    use malachite_base::num::modular::traits::ModPowerOf2;
    let mut c = Natural::TWO;
    while r != 0u32 {
        let w = u64::exact_from(&(&r).mod_power_of_2(4)) + 1;
        r >>= 4u32;
        let mut q = core::cmp::max(u64::exact_from(&(&r).mod_power_of_2(w)), 2);
        r >>= w;
        while !q.is_prime() {
            q += 1;
        }
        c *= Natural::from(q);
    }
    let p = c + Natural::ONE;
    if p.is_prime() { Some(p) } else { None }
}

// Maps a triple `(x, y, m)` with `x` and `y` less than `m` to a discrete-logarithm input `(b, a,
// n)`, where the multiplicative order of `a` modulo `n` has only small prime factors, so that the
// logarithm is quick to find. The two halves of the bits of `m` give primes p and q with p - 1 and
// q - 1 smooth, and the low two bits of `x` choose `n`: p, p q, p^2 if p is less than 2^32 (and p
// otherwise), or p times a power of 2 of up to 8 bits. `a` is `y` modulo `n`, and `b` is `a` raised
// to `x` shifted right by 3 when bit 2 of `x` is set, and `x` modulo `n` otherwise.
pub(crate) fn natural_discrete_log_triple(
    (x, y, m): (Natural, Natural, Natural),
) -> Option<(Natural, Natural, Natural)> {
    use malachite_base::num::arithmetic::traits::Square;
    use malachite_base::num::conversion::traits::ExactFrom;
    use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
    use malachite_base::num::modular::traits::{ModPow, ModPowerOf2};
    let half = m.significant_bits() >> 1;
    let p = natural_smooth_prime((&m).mod_power_of_2(half))?;
    let n = match u64::exact_from(&(&x).mod_power_of_2(2)) {
        0 => p,
        1 => {
            let q = natural_smooth_prime(&m >> half)?;
            if q == p {
                return None;
            }
            p * q
        }
        2 => {
            if p.significant_bits() <= 32 {
                (&p).square()
            } else {
                p
            }
        }
        _ => p << (u64::exact_from(&(&x >> 3u32).mod_power_of_2(3)) + 1),
    };
    let a = y % &n;
    let b = if x.get_bit(2) {
        (&a).mod_pow(&(x >> 3u32), &n)
    } else {
        x % &n
    };
    Some((b, a, n))
}

// All `(Natural, Natural, Natural)` `(b, a, n)` where `n` is positive, `a` and `b` are less than
// `n`, and the multiplicative order of `a` modulo the part of `n` coprime to it has only small
// prime factors.
pub fn natural_triple_gen_var_12() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_12,
        &random_natural_triple_gen_var_12,
        &special_random_natural_triple_gen_var_11,
    )
}

// All triples of `Natural` where the third `Natural` is positive.
pub fn natural_triple_gen_var_4() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_4,
        &random_natural_triple_gen_var_4,
        &special_random_natural_triple_gen_var_4,
    )
}

// All triples of `Natural` where the first element is less than the third.
pub fn natural_triple_gen_var_5() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_5,
        &random_natural_triple_gen_var_5,
        &special_random_natural_triple_gen_var_5,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_triple_gen_var_5_nrm() -> Generator<(
    (BigUint, BigUint, BigUint),
    (rug::Integer, rug::Integer, rug::Integer),
    (Natural, Natural, Natural),
)> {
    Generator::new(
        &|| natural_triple_nrm(exhaustive_natural_triple_gen_var_5()),
        &|config| natural_triple_nrm(random_natural_triple_gen_var_5(config)),
        &|config| natural_triple_nrm(special_random_natural_triple_gen_var_5(config)),
    )
}

// All triples of positive `Natural`s.
pub fn natural_triple_gen_var_6() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_6,
        &random_natural_triple_gen_var_6,
        &special_random_natural_triple_gen_var_6,
    )
}

// All triples of `Natural`s where the first is greater than or equal to the product of the second
// and third.
pub fn natural_triple_gen_var_7() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_7,
        &random_natural_triple_gen_var_7,
        &special_random_natural_triple_gen_var_7,
    )
}

// All triples of `Natural`s where the third `Natural` is odd.
pub fn natural_triple_gen_var_8() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_8,
        &random_natural_triple_gen_var_8,
        &special_random_natural_triple_gen_var_8,
    )
}

// All triples of `Natural`s where the second and third `Natural`s are odd.
pub fn natural_triple_gen_var_9() -> Generator<(Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_triple_gen_var_9,
        &random_natural_triple_gen_var_9,
        &special_random_natural_triple_gen_var_9,
    )
}

// -- (Natural, Natural, Natural, Natural) --

// All quadruples of `Natural` where the first three elements are each less than the fourth.
pub fn natural_quadruple_gen_var_1() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_1,
        &random_natural_quadruple_gen_var_1,
        &special_random_natural_quadruple_gen_var_1,
    )
}

// All `(Natural, Natural, Natural, u64, Natural)` where the first three `Natural`s are less than
// the last, and the `u64` is small.
pub fn natural_natural_natural_unsigned_natural_quintuple_gen_var_1()
-> Generator<(Natural, Natural, Natural, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_natural_quintuple_gen_var_1,
        &random_natural_natural_natural_unsigned_natural_quintuple_gen_var_1,
        &special_random_natural_natural_natural_unsigned_natural_quintuple_gen_var_1,
    )
}

// All quadruples of `Natural` where the first two elements are each smaller than the fourth.
pub fn natural_quadruple_gen_var_2() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_2,
        &random_natural_quadruple_gen_var_2,
        &special_random_natural_quadruple_gen_var_2,
    )
}

// All quadruples of `Natural` where the first element is less than the fourth.
pub fn natural_quadruple_gen_var_3() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_3,
        &random_natural_quadruple_gen_var_3,
        &special_random_natural_quadruple_gen_var_3,
    )
}

// All `(Natural, Natural, Natural, Natural)` quadruples where $xy \geq zw$: the inputs of
// `mul_sub_mul` that do not panic.
pub fn natural_quadruple_gen_var_4() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_4,
        &random_natural_quadruple_gen_var_4,
        &special_random_natural_quadruple_gen_var_4,
    )
}

// All `(Natural, Natural, Natural, Natural)` that are valid inputs `(r1, m1, r2, m2)` to
// `Natural::crt`: the residues are reduced modulo their moduli.
pub fn natural_quadruple_gen_var_5() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_5,
        &random_natural_quadruple_gen_var_5,
        &special_random_natural_quadruple_gen_var_5,
    )
}

// -- (Natural, Natural, Natural, PrimitiveUnsigned) --

// All `(Natural, Natural, Natural, T)` where `T` is unsigned and small.
pub fn natural_natural_natural_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_1,
        &random_natural_natural_natural_unsigned_quadruple_gen_var_1,
        &special_random_natural_natural_natural_unsigned_quadruple_gen_var_1,
    )
}

// All `(Natural, Natural, Natural, u64)` where all `Natural`s are less than 2 to the power of the
// `u64`.
pub fn natural_natural_natural_unsigned_quadruple_gen_var_2()
-> Generator<(Natural, Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_2,
        &random_natural_natural_natural_unsigned_quadruple_gen_var_2,
        &special_random_natural_natural_natural_unsigned_quadruple_gen_var_2,
    )
}

// All `(Natural, Natural, Natural, u64, u64)` where all `Natural`s are less than 2 to the power of
// the last `u64`, and the first `u64` is small.
pub fn natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1()
-> Generator<(Natural, Natural, Natural, u64, u64)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1,
        &random_natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1,
        &special_random_natural_natural_natural_unsigned_unsigned_quintuple_gen_var_1,
    )
}

// All `(Natural, Natural, Natural, u64)` where the first two `Natural`s are less than 2 to the
// power of the `u64`.
pub fn natural_natural_natural_unsigned_quadruple_gen_var_3()
-> Generator<(Natural, Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_3,
        &random_natural_natural_natural_unsigned_quadruple_gen_var_3,
        &special_random_natural_natural_natural_unsigned_quadruple_gen_var_3,
    )
}

// All `(Natural, Natural, Natural, u64)` where the first `Natural` is less than 2 to the power of
// the `u64`.
pub fn natural_natural_natural_unsigned_quadruple_gen_var_4()
-> Generator<(Natural, Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_natural_natural_unsigned_quadruple_gen_var_4,
        &random_natural_natural_natural_unsigned_quadruple_gen_var_4,
        &special_random_natural_natural_natural_unsigned_quadruple_gen_var_4,
    )
}

// -- (Natural, Natural, PrimitiveFloat) --

pub fn natural_natural_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_primitive_float_triple_gen,
        &random_natural_natural_primitive_float_triple_gen,
        &special_random_natural_natural_primitive_float_triple_gen,
    )
}

// -- (Natural, Natural, PrimitiveSigned) --

pub fn natural_natural_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_signed_triple_gen,
        &random_natural_natural_primitive_int_triple_gen,
        &special_random_natural_natural_signed_triple_gen,
    )
}

// All `(Natural, Natural, T)` where the `T` is signed and small, and the first `Natural` is smaller
// than the second.
pub fn natural_natural_signed_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_signed_triple_gen_var_1,
        &random_natural_natural_signed_triple_gen_var_1,
        &special_random_natural_natural_signed_triple_gen_var_1,
    )
}

// -- (Natural, Natural, PrimitiveUnsigned) --

pub fn natural_natural_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen,
        &random_natural_natural_primitive_int_triple_gen,
        &special_random_natural_natural_unsigned_triple_gen,
    )
}

// All `(Natural, Natural, T)` where `T` is unsigned and small.
pub fn natural_natural_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_1,
        &random_natural_natural_unsigned_triple_gen_var_1,
        &special_random_natural_natural_unsigned_triple_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_natural_unsigned_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, rug::Integer, T), (Natural, Natural, T))> {
    Generator::new(
        &|| natural_natural_triple_1_2_rm(exhaustive_natural_natural_unsigned_triple_gen_var_1()),
        &|config| {
            natural_natural_triple_1_2_rm(random_natural_natural_unsigned_triple_gen_var_1(config))
        },
        &|config| {
            natural_natural_triple_1_2_rm(special_random_natural_natural_unsigned_triple_gen_var_1(
                config,
            ))
        },
    )
}

// All `(Natural, Natural, T)` where `T` is unsigned and small, and the `Natural`s are equal mod 2
// to the power of the `T`.
pub fn natural_natural_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, T)>
where
    Natural: Shl<T, Output = Natural>,
{
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_2,
        &random_natural_natural_unsigned_triple_gen_var_2,
        &special_random_natural_natural_unsigned_triple_gen_var_2,
    )
}

// All `(Natural, Natural, T)` where `T` is unsigned and small, and the `Natural`s are not equal mod
// 2 to the power of the `T`.
pub fn natural_natural_unsigned_triple_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_3,
        &random_natural_natural_unsigned_triple_gen_var_3,
        &special_random_natural_natural_unsigned_triple_gen_var_3,
    )
}

// All `(Natural, Natural, u64)` where both `Natural`s are less than 2 to the power of the `u64`.
pub fn natural_natural_unsigned_triple_gen_var_4() -> Generator<(Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_4,
        &random_natural_natural_unsigned_triple_gen_var_4,
        &special_random_natural_natural_unsigned_triple_gen_var_4,
    )
}

// All `(Natural, Natural, u64)` where the first `Natural` is less than 2 to the power of the `u64`.
pub fn natural_natural_unsigned_triple_gen_var_5() -> Generator<(Natural, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_5,
        &random_natural_natural_unsigned_triple_gen_var_5,
        &special_random_natural_natural_unsigned_triple_gen_var_5,
    )
}

// All `(Natural, Natural, T)` where the `T` is unsigned and small, and the first `Natural` is
// smaller than the second.
pub fn natural_natural_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>()
-> Generator<(Natural, Natural, T)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_triple_gen_var_6,
        &random_natural_natural_unsigned_triple_gen_var_6,
        &special_random_natural_natural_unsigned_triple_gen_var_6,
    )
}

// -- (Natural, Natural, RoundingMode) --

// All `(Natural, Natural, RoundingMode)` triples where the second `Natural` is positive and if the
// `RoundingMode` is `Exact`, the first `Natural` is divisible by the second.
pub fn natural_natural_rounding_mode_triple_gen_var_1()
-> Generator<(Natural, Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_natural_rounding_mode_triple_gen_var_1,
        &random_natural_natural_rounding_mode_triple_gen_var_1,
        &special_random_natural_natural_rounding_mode_triple_gen_var_1,
    )
}

// All `(Natural, Natural, RoundingMode)` triples that are a valid input to
// `Natural::round_to_multiple`.
pub fn natural_natural_rounding_mode_triple_gen_var_2()
-> Generator<(Natural, Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_natural_rounding_mode_triple_gen_var_2,
        &random_natural_natural_rounding_mode_triple_gen_var_2,
        &special_random_natural_natural_rounding_mode_triple_gen_var_2,
    )
}

// All `(Natural, Natural, RoundingMode)` triples that are a valid input to
// `Natural::average_round`.
pub fn natural_natural_rounding_mode_triple_gen_var_3()
-> Generator<(Natural, Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_natural_rounding_mode_triple_gen_var_3,
        &random_natural_natural_rounding_mode_triple_gen_var_3,
        &special_random_natural_natural_rounding_mode_triple_gen_var_3,
    )
}

// -- (Natural, PrimitiveFloat) --

pub fn natural_primitive_float_pair_gen<T: PrimitiveFloat>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_primitive_float_pair_gen,
        &random_natural_primitive_float_pair_gen,
        &special_random_natural_primitive_float_pair_gen,
    )
}

pub fn natural_primitive_float_pair_gen_rm<T: PrimitiveFloat>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_primitive_float_pair_gen()),
        &|config| natural_pair_1_rm(random_natural_primitive_float_pair_gen(config)),
        &|config| natural_pair_1_rm(special_random_natural_primitive_float_pair_gen(config)),
    )
}

// -- (Natural, PrimitiveFloat, PrimitiveFloat) --

pub fn natural_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Natural, T, T)> {
    Generator::new(
        &exhaustive_natural_primitive_float_primitive_float_triple_gen,
        &random_natural_primitive_float_primitive_float_triple_gen,
        &special_random_natural_primitive_float_primitive_float_triple_gen,
    )
}

// -- (Natural, PrimitiveSigned) --

pub fn natural_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_signed_pair_gen,
        &random_natural_primitive_int_pair_gen,
        &special_random_natural_signed_pair_gen,
    )
}

pub fn natural_signed_pair_gen_rm<T: PrimitiveSigned>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_signed_pair_gen()),
        &|config| natural_pair_1_rm(random_natural_primitive_int_pair_gen(config)),
        &|config| natural_pair_1_rm(special_random_natural_signed_pair_gen(config)),
    )
}

// All pairs of `Natural` and signed `T`, where the `T` is natural (non-negative).
pub fn natural_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_signed_pair_gen_var_1,
        &random_natural_signed_pair_gen_var_1,
        &special_random_natural_signed_pair_gen_var_1,
    )
}

// All `(Natural, T)` where `T` is signed and small.
pub fn natural_signed_pair_gen_var_2<T: PrimitiveSigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_signed_pair_gen_var_2,
        &random_natural_signed_pair_gen_var_2,
        &special_random_natural_signed_pair_gen_var_2,
    )
}

pub fn natural_signed_pair_gen_var_2_rm<T: PrimitiveSigned>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_signed_pair_gen_var_2()),
        &|config| natural_pair_1_rm(random_natural_signed_pair_gen_var_2(config)),
        &|config| natural_pair_1_rm(special_random_natural_signed_pair_gen_var_2(config)),
    )
}

// All `(Natural, T)` where `T` is signed and the `Natural` is positive.
pub fn natural_signed_pair_gen_var_3<T: PrimitiveSigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_signed_pair_gen_var_3,
        &random_natural_primitive_int_pair_gen_var_1,
        &special_random_natural_signed_pair_gen_var_3,
    )
}

// All `(Natural, T)` where `T` is signed and small, the `Natural` is positive, and the `Natural`s
// bit length is a multiple of the limb bit length.
pub fn natural_signed_pair_gen_var_4<T: PrimitiveSigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_signed_pair_gen_var_4,
        &random_natural_signed_pair_gen_var_3,
        &special_random_natural_signed_pair_gen_var_4,
    )
}

// -- (Natural, PrimitiveSigned, PrimitiveSigned) --

pub fn natural_signed_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Natural, T, T)> {
    Generator::new(
        &exhaustive_natural_signed_signed_triple_gen,
        &random_natural_primitive_int_primitive_int_triple_gen,
        &special_random_natural_signed_signed_triple_gen,
    )
}

// -- (Natural, PrimitiveSigned, PrimitiveUnsigned) --

type T2<T> = Generator<(Natural, T, u64)>;
// All `(Natural, T, u64)` where the `Natural` is less than 2 to the power of the `u64`, and the `T`
// is small and signed.
pub fn natural_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned>() -> T2<T> {
    Generator::new(
        &exhaustive_natural_signed_unsigned_triple_gen_var_1,
        &random_natural_signed_unsigned_triple_gen_var_1,
        &special_random_natural_signed_unsigned_triple_gen_var_1,
    )
}

// All `(Natural, T, U)` where `T` is signed and small and `U` is unsigned, small, and positive.
pub fn natural_signed_unsigned_triple_gen_var_2<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Natural, T, U)> {
    Generator::new(
        &exhaustive_natural_signed_unsigned_triple_gen_var_2,
        &random_natural_signed_unsigned_triple_gen_var_2,
        &special_random_natural_signed_unsigned_triple_gen_var_2,
    )
}

// -- (Natural, PrimitiveSigned, RoundingMode) --

// All `(Natural, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Natural::shl_round`.
pub fn natural_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Natural, T, RoundingMode)>
where
    Natural: Shr<T, Output = Natural>,
{
    Generator::new(
        &exhaustive_natural_signed_rounding_mode_triple_gen_var_1,
        &random_natural_signed_rounding_mode_triple_gen_var_1,
        &special_random_natural_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(Natural, T, RoundingMode)` where `T` is signed and the triple is a valid input to
// `Natural::shr_round`.
pub fn natural_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Generator::new(
        &exhaustive_natural_signed_rounding_mode_triple_gen_var_2,
        &random_natural_signed_rounding_mode_triple_gen_var_2,
        &special_random_natural_signed_rounding_mode_triple_gen_var_2,
    )
}

// -- (Natural, PrimitiveUnsigned) --

pub fn natural_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen,
        &random_natural_primitive_int_pair_gen,
        &special_random_natural_unsigned_pair_gen,
    )
}

pub fn natural_unsigned_pair_gen_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_unsigned_pair_gen()),
        &|config| natural_pair_1_rm(random_natural_primitive_int_pair_gen(config)),
        &|config| natural_pair_1_rm(special_random_natural_unsigned_pair_gen(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_unsigned_pair_gen_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigUint, T), (rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_nrm(exhaustive_natural_unsigned_pair_gen()),
        &|config| natural_pair_1_nrm(random_natural_primitive_int_pair_gen(config)),
        &|config| natural_pair_1_nrm(special_random_natural_unsigned_pair_gen(config)),
    )
}

// All `(Natural, T)` where `T` is unsigned and the `T` is at least 2 and at most `U::MAX`.
pub fn natural_unsigned_pair_gen_var_1<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: PrimitiveInt,
>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_primitive_int_pair_gen_var_1::<T, U>,
        &random_natural_unsigned_pair_gen_var_1::<T, U>,
        &special_random_natural_unsigned_pair_gen_var_1::<T, U>,
    )
}

// All `(Natural, T)` where `T` is unsigned and the `T` is at least 2.
pub fn natural_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_primitive_int_pair_gen_var_2,
        &random_natural_unsigned_pair_gen_var_2,
        &special_random_natural_unsigned_pair_gen_var_2,
    )
}

// All `(Natural, T)` where `T` is unsigned and between 2 and 36, inclusive.
pub fn natural_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_1,
        &random_natural_unsigned_pair_gen_var_3,
        &special_random_natural_unsigned_pair_gen_var_3,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_unsigned_pair_gen_var_3_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigUint, T), (rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_nrm(exhaustive_natural_unsigned_pair_gen_var_1()),
        &|config| natural_pair_1_nrm(random_natural_unsigned_pair_gen_var_3(config)),
        &|config| natural_pair_1_nrm(special_random_natural_unsigned_pair_gen_var_3(config)),
    )
}

// All `(Natural, T)` where `T` is unsigned and small.
pub fn natural_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_2,
        &random_natural_unsigned_pair_gen_var_4,
        &special_random_natural_unsigned_pair_gen_var_4,
    )
}

pub fn natural_unsigned_pair_gen_var_4_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_unsigned_pair_gen_var_2()),
        &|config| natural_pair_1_rm(random_natural_unsigned_pair_gen_var_4(config)),
        &|config| natural_pair_1_rm(special_random_natural_unsigned_pair_gen_var_4(config)),
    )
}

pub fn natural_unsigned_pair_gen_var_4_nm<T: PrimitiveUnsigned>()
-> Generator<((BigUint, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_nm(exhaustive_natural_unsigned_pair_gen_var_2()),
        &|config| natural_pair_1_nm(random_natural_unsigned_pair_gen_var_4(config)),
        &|config| natural_pair_1_nm(special_random_natural_unsigned_pair_gen_var_4(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_unsigned_pair_gen_var_4_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigUint, T), (rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_nrm(exhaustive_natural_unsigned_pair_gen_var_2()),
        &|config| natural_pair_1_nrm(random_natural_unsigned_pair_gen_var_4(config)),
        &|config| natural_pair_1_nrm(special_random_natural_unsigned_pair_gen_var_4(config)),
    )
}

// All `(Natural, T)` where the `Natural` is at least 2 and the `T` is unsigned and small.
pub fn natural_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_3,
        &random_natural_unsigned_pair_gen_var_5,
        &special_random_natural_unsigned_pair_gen_var_12,
    )
}

// All `(Natural, T)`, where the `T` is between 1 and `T::WIDTH`, inclusive.
pub fn natural_unsigned_pair_gen_var_6<T: PrimitiveInt>() -> Generator<(Natural, u64)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_4::<T>,
        &random_natural_unsigned_pair_gen_var_6::<T>,
        &special_random_natural_unsigned_pair_gen_var_5::<T>,
    )
}

// All `(Natural, T)` where the `T` is unsigned, positive, and small.
pub fn natural_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_primitive_int_pair_gen_var_3,
        &random_natural_unsigned_pair_gen_var_7,
        &special_random_natural_unsigned_pair_gen_var_6,
    )
}

pub fn natural_unsigned_pair_gen_var_7_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_rm(exhaustive_natural_primitive_int_pair_gen_var_3()),
        &|config| natural_pair_1_rm(random_natural_unsigned_pair_gen_var_7(config)),
        &|config| natural_pair_1_rm(special_random_natural_unsigned_pair_gen_var_6(config)),
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_unsigned_pair_gen_var_7_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigUint, T), (rug::Integer, T), (Natural, T))> {
    Generator::new(
        &|| natural_pair_1_nrm(exhaustive_natural_primitive_int_pair_gen_var_3()),
        &|config| natural_pair_1_nrm(random_natural_unsigned_pair_gen_var_7(config)),
        &|config| natural_pair_1_nrm(special_random_natural_unsigned_pair_gen_var_6(config)),
    )
}

// All `(Natural, T)` where the `Natural` is positive and the `T` is unsigned, positive, and small.
pub fn natural_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_primitive_int_pair_gen_var_4,
        &random_natural_unsigned_pair_gen_var_8,
        &special_random_natural_unsigned_pair_gen_var_7,
    )
}

// All `(Natural, u64)`s where the `T` is unsigned and small, and the `Natural` is divisible by 2 to
// the power of the `T`.
pub fn natural_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_5,
        &random_natural_unsigned_pair_gen_var_9,
        &special_random_natural_unsigned_pair_gen_var_8,
    )
}

// All `(Natural, u64)`s where the `T` is unsigned and small, and the `Natural` is not divisible by
// 2 to the power of the `T`.
pub fn natural_unsigned_pair_gen_var_10<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_6,
        &random_natural_unsigned_pair_gen_var_10,
        &special_random_natural_unsigned_pair_gen_var_9,
    )
}

// All `(Natural, u64)` where the `Natural` is less than 2 to the power of the `u64`.
pub fn natural_unsigned_pair_gen_var_11() -> Generator<(Natural, u64)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_7,
        &random_natural_unsigned_pair_gen_var_11,
        &special_random_natural_unsigned_pair_gen_var_10,
    )
}

// All `(Natural, T)` where the `Natural` is positive and the `T` is unsigned.
pub fn natural_unsigned_pair_gen_var_12<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_8,
        &random_natural_primitive_int_pair_gen_var_1,
        &special_random_natural_unsigned_pair_gen_var_11,
    )
}

// All `(Natural, T)` where the `Natural` is positive and the `T` is unsigned and small.
pub fn natural_unsigned_pair_gen_var_13<T: PrimitiveUnsigned>() -> Generator<(Natural, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_9,
        &random_natural_unsigned_pair_gen_var_12,
        &special_random_natural_unsigned_pair_gen_var_13,
    )
}

// All `(Natural, u64)` where the `Natural` is nonzero and less than 2 to the power of the `u64`.
pub fn natural_unsigned_pair_gen_var_14() -> Generator<(Natural, u64)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_10,
        &random_natural_unsigned_pair_gen_var_13,
        &special_random_natural_unsigned_pair_gen_var_14,
    )
}

// All `(Natural, u64)` where the `u64` is at most 12 and the `Natural` is less than 2 to the power
// of the `u64`.
pub fn natural_unsigned_pair_gen_var_15() -> Generator<(Natural, u64)> {
    Generator::new(
        &exhaustive_natural_unsigned_pair_gen_var_11,
        &random_natural_unsigned_pair_gen_var_14,
        &special_random_natural_unsigned_pair_gen_var_15,
    )
}

// -- (Natural, PrimitiveUnsigned, bool) --

// All `(Natural, T, bool)` where `T` is unsigned and small.
pub fn natural_unsigned_bool_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, bool)> {
    Generator::new(
        &exhaustive_natural_unsigned_bool_triple_gen_var_1,
        &random_natural_unsigned_bool_triple_gen_var_1,
        &special_random_natural_unsigned_bool_triple_gen_var_1,
    )
}

#[allow(clippy::type_complexity)]
pub fn natural_unsigned_bool_triple_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Integer, T, bool), (Natural, T, bool))> {
    Generator::new(
        &|| natural_triple_1_rm(exhaustive_natural_unsigned_bool_triple_gen_var_1()),
        &|config| natural_triple_1_rm(random_natural_unsigned_bool_triple_gen_var_1(config)),
        &|config| {
            natural_triple_1_rm(special_random_natural_unsigned_bool_triple_gen_var_1(
                config,
            ))
        },
    )
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn natural_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> Generator<(Natural, T, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen,
        &random_natural_primitive_int_primitive_int_triple_gen,
        &special_random_natural_unsigned_unsigned_triple_gen,
    )
}

// All `(Natural, T, U)` where `T` and `U` are unsigned, the `T` is between 2 and 36, inclusive, and
// the `U` is small.
pub fn natural_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> Generator<(Natural, T, U)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen_var_1,
        &random_natural_unsigned_unsigned_triple_gen_var_1,
        &special_random_natural_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(Natural, u64, T)` where `T` is unsigned, `U` is a primitive int, the `u64` is between 1 and
// `U::WIDTH`, inclusive, and the `T` is small.
pub fn natural_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned, U: PrimitiveInt>()
-> Generator<(Natural, u64, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen_var_2::<T, U>,
        &random_natural_unsigned_unsigned_triple_gen_var_2::<T, U>,
        &special_random_natural_unsigned_unsigned_triple_gen_var_2::<T, U>,
    )
}

// All `(Natural, T, U)` where `T` and `U` are unsigned, the `T` and the `U` are small, and the `T`
// is positive.
pub fn natural_unsigned_unsigned_triple_gen_var_3<T: PrimitiveUnsigned, U: PrimitiveUnsigned>()
-> Generator<(Natural, T, U)> {
    Generator::new(
        &exhaustive_natural_primitive_int_unsigned_triple_gen_var_3,
        &random_natural_unsigned_unsigned_triple_gen_var_3,
        &special_random_natural_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(Natural, T, T)` where `T` is unsigned, both `T`s are small, and the first `T` is less than
// or equal to the second.
pub fn natural_unsigned_unsigned_triple_gen_var_4<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen_var_3,
        &random_natural_unsigned_unsigned_triple_gen_var_4,
        &special_random_natural_unsigned_unsigned_triple_gen_var_4,
    )
}

// All `(Natural, T, T)` where `T` is unsigned and both `T`s are small.
pub fn natural_unsigned_unsigned_triple_gen_var_5<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, T)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen_var_4,
        &random_natural_unsigned_unsigned_triple_gen_var_5,
        &special_random_natural_unsigned_unsigned_triple_gen_var_5,
    )
}

// All `(Natural, T, u64)` where the `Natural` is less than 2 to the power of the `u64`, and the `T`
// is small and unsigned.
pub fn natural_unsigned_unsigned_triple_gen_var_6<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, u64)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_triple_gen_var_5,
        &random_natural_unsigned_unsigned_triple_gen_var_6,
        &special_random_natural_unsigned_unsigned_triple_gen_var_6,
    )
}

// -- (Natural, PrimitiveUnsigned, PrimitiveUnsigned, Natural) --

// All `(Natural, T, T, Natural)` where `T` is unsigned and the first `T` is smaller than the
// second.
pub fn natural_unsigned_unsigned_natural_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, T, Natural)> {
    Generator::new(
        &exhaustive_natural_unsigned_unsigned_natural_quadruple_gen_var_1,
        &random_natural_unsigned_unsigned_natural_triple_gen_var_1,
        &special_random_natural_unsigned_unsigned_natural_quadruple_gen_var_1,
    )
}

// -- (Natural, PrimitiveUnsigned, RoundingMode) --

// All `(Natural, T, RoundingMode)` where `T` is unsigned and the triple is a valid input to
// `Natural::shr_round`.
pub fn natural_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Natural, T, RoundingMode)>
where
    Natural: Shl<T, Output = Natural>,
{
    Generator::new(
        &exhaustive_natural_unsigned_rounding_mode_triple_gen_var_1,
        &random_natural_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_natural_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// var 2 is in malachite-float

// -- (Natural, u64, RoundingMode, Ordering) --

// All `(Natural, u64, RoundingMode, Ordering)` that are valid inputs to
// `Natural::shr_round_with_ordering`.
pub fn natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1()
-> Generator<(Natural, u64, RoundingMode, Ordering)> {
    Generator::new(
        &exhaustive_natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
        &random_natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
        &special_random_natural_unsigned_rounding_mode_ordering_quadruple_gen_var_1,
    )
}

// -- (Natural, PrimitiveUnsigned, Vec<bool>) --

// All `(Natural, u64, Vec<bool>)` where the `u64` is small and the `Vec<bool>` has as many elements
// as the `Natural` has digits when expessed in base 2 to the power of the `u64`.
pub fn natural_unsigned_bool_vec_triple_gen_var_1() -> Generator<(Natural, u64, Vec<bool>)> {
    Generator::new(
        &exhaustive_natural_unsigned_bool_vec_triple_gen_var_1,
        &random_natural_unsigned_bool_vec_triple_gen_var_1,
        &special_random_natural_unsigned_bool_vec_triple_gen_var_1,
    )
}

// All `(Natural, u64, Vec<bool>)` where the `u64` is between 1 and `T::WIDTH`, inclusive, and the
// `Vec<bool>` has as many elements as the `Natural` has digits when expessed in base 2 to the power
// of the `u64`.
pub fn natural_unsigned_bool_vec_triple_gen_var_2<T: PrimitiveInt>()
-> Generator<(Natural, u64, Vec<bool>)> {
    Generator::new(
        &exhaustive_natural_unsigned_bool_vec_triple_gen_var_2::<T>,
        &random_natural_unsigned_bool_vec_triple_gen_var_2::<T>,
        &special_random_natural_unsigned_bool_vec_triple_gen_var_2::<T>,
    )
}

// -- (Natural, RoundingMode) --

pub fn natural_rounding_mode_pair_gen() -> Generator<(Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_rounding_mode_pair_gen,
        &random_natural_rounding_mode_pair_gen,
        &special_random_natural_rounding_mode_pair_gen,
    )
}

// All `(Natural, RoundingMode)` pairs that are valid inputs to `T::rounding_from`.
pub fn natural_rounding_mode_pair_gen_var_1<
    T: for<'a> ConvertibleFrom<&'a Natural> + PrimitiveFloat,
>() -> Generator<(Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_rounding_mode_pair_gen_var_1::<T>,
        &random_natural_rounding_mode_pair_gen_var_1::<T>,
        &special_random_natural_rounding_mode_pair_gen_var_1::<T>,
    )
}

// All `(Natural, RoundingMode)` pairs where the `Natural` is positive.
pub fn natural_rounding_mode_pair_gen_var_2() -> Generator<(Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_rounding_mode_pair_gen_var_2,
        &random_natural_rounding_mode_pair_gen_var_2,
        &special_random_natural_rounding_mode_pair_gen_var_2,
    )
}

// -- (Natural, String) --

// All `(Natural, String)` where the `String` is a valid single-conversion `%Z` printf format
// string, for `gmp_format` with a `Natural`.
pub fn natural_string_pair_gen_var_1() -> Generator<(Natural, String)> {
    Generator::new(
        &exhaustive_natural_string_pair_gen_var_1,
        &random_natural_string_pair_gen_var_1,
        &special_random_natural_string_pair_gen_var_1,
    )
}

// -- (Natural, ToSciOptions) --

pub fn natural_to_sci_options_pair_gen() -> Generator<(Natural, ToSciOptions)> {
    Generator::new(
        &exhaustive_natural_to_sci_options_pair_gen,
        &random_natural_to_sci_options_pair_gen,
        &special_random_natural_to_sci_options_pair_gen,
    )
}

// All `(Natural, ToSciOptions)` pairs where the `Natural` can be formatted using the options.
pub fn natural_to_sci_options_pair_gen_var_1() -> Generator<(Natural, ToSciOptions)> {
    Generator::new(
        &exhaustive_natural_to_sci_options_pair_gen_var_1,
        &random_natural_to_sci_options_pair_gen_var_1,
        &special_random_natural_to_sci_options_pair_gen_var_1,
    )
}

// -- (Natural, Vec<bool>) --

// All `(Natural, Vec<bool>)` pairs where the length of the `Vec` is the number of limbs of the
// `Natural`.
pub fn natural_bool_vec_pair_gen_var_1() -> Generator<(Natural, Vec<bool>)> {
    Generator::new(
        &exhaustive_natural_bool_vec_pair_gen_var_1,
        &random_natural_bool_vec_pair_gen_var_1,
        &special_random_natural_bool_vec_pair_gen_var_1,
    )
}

// All `(Natural, Vec<bool>)` pairs where the length of the `Vec` is the number of significant bits
// of the `Natural`.
pub fn natural_bool_vec_pair_gen_var_2() -> Generator<(Natural, Vec<bool>)> {
    Generator::new(
        &exhaustive_natural_bool_vec_pair_gen_var_2,
        &random_natural_bool_vec_pair_gen_var_2,
        &special_random_natural_bool_vec_pair_gen_var_2,
    )
}

// -- (PrimitiveUnsigned, bool) --

#[allow(clippy::redundant_comparisons)]
pub(crate) const fn limbs_odd_factorial_valid(n: usize, b: bool) -> bool {
    !b || n > ODD_DOUBLEFACTORIAL_TABLE_LIMIT + 1 && n >= FAC_DSC_THRESHOLD
}

// All `(T, u63>)` that are valid arguments to `limbs_odd_factorial`.
pub fn unsigned_bool_pair_gen_var_1() -> Generator<(usize, bool)> {
    Generator::new_no_special(
        &exhaustive_unsigned_bool_pair_gen_var_1,
        &random_unsigned_bool_pair_gen_var_1,
    )
}

// -- (PrimitiveUnsigned, PrimitiveUnsigned) --

// vars 1 through 44 are in malachite-base

// All `(T, T)` where `T` is unsigned, both `T`s are small, the first `T` is greater than or equal
// to the second, and both are greater than `ODD_FACTORIAL_TABLE_LIMIT`.
pub fn unsigned_pair_gen_var_45<T: PrimitiveUnsigned>() -> Generator<(T, T)> {
    Generator::new_no_special(
        &exhaustive_unsigned_pair_gen_var_32,
        &random_unsigned_pair_gen_var_33,
    )
}

// All `(T, T)` where `T` is unsigned, both `T`s are small, the first `T` is greater than or equal
// to the second, and the second is at least 2 and no greater than `ODD_FACTORIAL_TABLE_LIMIT`.
pub fn unsigned_pair_gen_var_46<T: PrimitiveUnsigned>() -> Generator<(T, T)> {
    Generator::new_no_special(
        &exhaustive_unsigned_pair_gen_var_33,
        &random_unsigned_pair_gen_var_34,
    )
}

// All `(T, T)` where `T` is unsigned, both `T`s are small, the first `T` is at least 2 more than
// the second, the second is at least 2, and the first is no greater than
// `ODD_FACTORIAL_EXTTABLE_LIMIT`.
pub fn unsigned_pair_gen_var_47<T: PrimitiveUnsigned>() -> Generator<(T, T)> {
    Generator::new_no_special(
        &exhaustive_unsigned_pair_gen_var_34,
        &random_unsigned_pair_gen_var_35,
    )
}

// All `(T, T)` where `T` is unsigned, both `T`s are small, the first `T` is greater than or equal
// to the second, and both are greater than `ODD_FACTORIAL_TABLE_LIMIT`.
pub fn unsigned_pair_gen_var_48<T: PrimitiveUnsigned>() -> Generator<(T, T)> {
    Generator::new_no_special(
        &exhaustive_unsigned_pair_gen_var_35,
        &random_unsigned_pair_gen_var_36,
    )
}

// All `(Limb, Limb)` that are valid inputs to `limbs_binomial_coefficient_limb_limb_goetgheluck`.
pub fn unsigned_pair_gen_var_49() -> Generator<(Limb, Limb)> {
    Generator::new_no_special(
        &exhaustive_unsigned_pair_gen_var_36,
        &random_unsigned_pair_gen_var_37,
    )
}

// var 50 is in malachite-base

// -- (PrimitiveUnsigned * 6) --

// var 2 is in malachite-base.

// All sextuples of unsigneds that are valid inputs to `limbs_div_mod_three_limb_by_two_limb`.
pub fn unsigned_sextuple_gen_var_2() -> Generator<(Limb, Limb, Limb, Limb, Limb, Limb)> {
    Generator::new(
        &exhaustive_unsigned_sextuple_gen_var_2,
        &random_unsigned_sextuple_gen_var_1,
        &special_random_unsigned_sextuple_gen_var_2,
    )
}

// -- (String, String, String) --

// All triples of `String`s corresponding to the serialization of a `num::BigUint`, a
// `rug::Integer`, and a `Natural`, respectively, into a string. The three numbers have the same
// value.
pub fn string_triple_gen_var_1() -> Generator<(String, String, String)> {
    Generator::new(
        &exhaustive_string_triple_gen_var_1,
        &random_string_triple_gen_var_1,
        &special_random_string_triple_gen_var_1,
    )
}

// All triples of `String`s corresponding to the serialization of a `num::BigInt`, a `rug::Integer`,
// and an `Integer`, respectively, into a string. The three numbers have the same value.
pub fn string_triple_gen_var_2() -> Generator<(String, String, String)> {
    Generator::new(
        &exhaustive_string_triple_gen_var_2,
        &random_string_triple_gen_var_2,
        &special_random_string_triple_gen_var_2,
    )
}

// var 3 is in malachite-q.

// -- Vec<GaussianInteger> --

pub fn gaussian_integer_vec_gen() -> Generator<Vec<GaussianInteger>> {
    Generator::new(
        &exhaustive_gaussian_integer_vec_gen,
        &random_gaussian_integer_vec_gen,
        &special_random_gaussian_integer_vec_gen,
    )
}

// -- Vec<Integer> --

pub fn integer_vec_gen() -> Generator<Vec<Integer>> {
    Generator::new(
        &exhaustive_integer_vec_gen,
        &random_integer_vec_gen,
        &special_random_integer_vec_gen,
    )
}

pub fn integer_vec_gen_nrm() -> Generator<(Vec<BigInt>, Vec<rug::Integer>, Vec<Integer>)> {
    Generator::new(
        &|| integer_vec_nrm(exhaustive_integer_vec_gen()),
        &|config| integer_vec_nrm(random_integer_vec_gen(config)),
        &|config| integer_vec_nrm(special_random_integer_vec_gen(config)),
    )
}

// -- (Vec<Integer>, Integer) --

pub fn integer_vec_integer_pair_gen() -> Generator<(Vec<Integer>, Integer)> {
    Generator::new(
        &exhaustive_integer_vec_integer_pair_gen,
        &random_integer_vec_integer_pair_gen,
        &special_random_integer_vec_integer_pair_gen,
    )
}

// -- (Vec<Integer>, Natural) --

pub fn integer_vec_natural_pair_gen() -> Generator<(Vec<Integer>, Natural)> {
    Generator::new(
        &exhaustive_integer_vec_natural_pair_gen,
        &random_integer_vec_natural_pair_gen,
        &special_random_integer_vec_natural_pair_gen,
    )
}

// -- (Vec<Integer>, Vec<Integer>, Integer) --

pub fn integer_vec_integer_vec_integer_triple_gen()
-> Generator<(Vec<Integer>, Vec<Integer>, Integer)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_integer_triple_gen,
        &random_integer_vec_integer_vec_integer_triple_gen,
        &special_random_integer_vec_integer_vec_integer_triple_gen,
    )
}

// All `(Vec<Integer>, Vec<Integer>, Integer)` where the two `Vec`s have the same length.
pub fn integer_vec_integer_vec_integer_triple_gen_var_1()
-> Generator<(Vec<Integer>, Vec<Integer>, Integer)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_integer_triple_gen_var_1,
        &random_integer_vec_integer_vec_integer_triple_gen_var_1,
        &special_random_integer_vec_integer_vec_integer_triple_gen_var_1,
    )
}

// -- Vec<Integer> (polynomial multiplication) --

// The tiny kernel that FLINT's dispatchers would choose for multiplying polynomials with
// coefficients `xs` and `ys`, both nonempty, if their lengths were short enough.
fn integer_vecs_mul_tiny_kernel(xs: &[Integer], ys: &[Integer]) -> Option<TinyKernel> {
    tiny_kernel(
        vec_max_bits(xs).0,
        vec_max_bits(ys).0,
        u64::exact_from(min(xs.len(), ys.len())),
        true,
    )
}

// Whether multiplying polynomials with coefficients `xs` and `ys` satisfies the preconditions of
// the single-word tiny kernels, such as `mul_to_out_tiny_1`.
pub(crate) fn integer_vecs_mul_is_tiny_1(xs: &[Integer], ys: &[Integer]) -> bool {
    integer_vecs_mul_tiny_kernel(xs, ys) == Some(TinyKernel::OneWord)
}

// Whether multiplying polynomials with coefficients `xs` and `ys` satisfies the preconditions of
// the double-word tiny kernels, such as `mul_to_out_tiny_2`, which those of the single-word kernels
// imply.
pub(crate) fn integer_vecs_mul_is_tiny_2(xs: &[Integer], ys: &[Integer]) -> bool {
    integer_vecs_mul_tiny_kernel(xs, ys).is_some()
}

// All nonempty `Vec<Integer>`s.
pub fn integer_vec_gen_var_1() -> Generator<Vec<Integer>> {
    Generator::new(
        &exhaustive_integer_vec_gen_var_1,
        &random_integer_vec_gen_var_1,
        &special_random_integer_vec_gen_var_1,
    )
}

// All nonempty `Vec<Integer>`s where the `Vec` satisfies the preconditions of
// `square_to_out_tiny_1`.
pub fn integer_vec_gen_var_2() -> Generator<Vec<Integer>> {
    Generator::new(
        &exhaustive_integer_vec_gen_var_2,
        &random_integer_vec_gen_var_2,
        &special_random_integer_vec_gen_var_2,
    )
}

// All nonempty `Vec<Integer>`s where the `Vec` satisfies the preconditions of
// `square_to_out_tiny_2`.
pub fn integer_vec_gen_var_3() -> Generator<Vec<Integer>> {
    Generator::new(
        &exhaustive_integer_vec_gen_var_3,
        &random_integer_vec_gen_var_3,
        &special_random_integer_vec_gen_var_3,
    )
}

// All pairs of nonempty `Vec<Integer>`s.
pub fn integer_vec_pair_gen_var_1() -> Generator<(Vec<Integer>, Vec<Integer>)> {
    Generator::new(
        &exhaustive_integer_vec_pair_gen_var_1,
        &random_integer_vec_pair_gen_var_1,
        &special_random_integer_vec_pair_gen_var_1,
    )
}

// All pairs of nonempty `Vec<Integer>`s where the `Vec`s satisfy the preconditions of
// `mul_to_out_tiny_1`.
pub fn integer_vec_pair_gen_var_2() -> Generator<(Vec<Integer>, Vec<Integer>)> {
    Generator::new(
        &exhaustive_integer_vec_pair_gen_var_2,
        &random_integer_vec_pair_gen_var_2,
        &special_random_integer_vec_pair_gen_var_2,
    )
}

// All pairs of nonempty `Vec<Integer>`s where the `Vec`s satisfy the preconditions of
// `mul_to_out_tiny_2`.
pub fn integer_vec_pair_gen_var_3() -> Generator<(Vec<Integer>, Vec<Integer>)> {
    Generator::new(
        &exhaustive_integer_vec_pair_gen_var_3,
        &random_integer_vec_pair_gen_var_3,
        &special_random_integer_vec_pair_gen_var_3,
    )
}

// All `(Vec<Integer>, u64)` where the `Vec` is nonempty and the `u64` is positive and less than
// twice the `Vec`'s length.
pub fn integer_vec_unsigned_pair_gen_var_1() -> Generator<(Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_pair_gen_var_1,
        &random_integer_vec_unsigned_pair_gen_var_1,
        &special_random_integer_vec_unsigned_pair_gen_var_1,
    )
}

// All `(Vec<Integer>, u64)` as in `integer_vec_unsigned_pair_gen_var_1`, where the `Vec` satisfies
// the preconditions of `square_to_out_tiny_1`.
pub fn integer_vec_unsigned_pair_gen_var_2() -> Generator<(Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_pair_gen_var_2,
        &random_integer_vec_unsigned_pair_gen_var_2,
        &special_random_integer_vec_unsigned_pair_gen_var_2,
    )
}

// All `(Vec<Integer>, u64)` as in `integer_vec_unsigned_pair_gen_var_1`, where the `Vec` satisfies
// the preconditions of `square_to_out_tiny_2`.
pub fn integer_vec_unsigned_pair_gen_var_3() -> Generator<(Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_pair_gen_var_3,
        &random_integer_vec_unsigned_pair_gen_var_3,
        &special_random_integer_vec_unsigned_pair_gen_var_3,
    )
}

// All `(Vec<Integer>, u64, u64)` where the `Vec` is nonempty and the `u64`s satisfy `x < y < 2 *
// len`, where `len` is the `Vec`'s length.
pub fn integer_vec_unsigned_unsigned_triple_gen_var_1() -> Generator<(Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_1,
        &random_integer_vec_unsigned_unsigned_triple_gen_var_1,
        &special_random_integer_vec_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(Vec<Integer>, u64, u64)` as in `integer_vec_unsigned_unsigned_triple_gen_var_1`, where the
// `Vec` satisfies the preconditions of `square_to_out_tiny_1`.
pub fn integer_vec_unsigned_unsigned_triple_gen_var_2() -> Generator<(Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_2,
        &random_integer_vec_unsigned_unsigned_triple_gen_var_2,
        &special_random_integer_vec_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(Vec<Integer>, u64, u64)` as in `integer_vec_unsigned_unsigned_triple_gen_var_1`, where the
// `Vec` satisfies the preconditions of `square_to_out_tiny_2`.
pub fn integer_vec_unsigned_unsigned_triple_gen_var_3() -> Generator<(Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_unsigned_triple_gen_var_3,
        &random_integer_vec_unsigned_unsigned_triple_gen_var_3,
        &special_random_integer_vec_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64)` where the `Vec`s are nonempty and the `u64` is positive
// and less than the sum of their lengths.
pub fn integer_vec_integer_vec_unsigned_triple_gen_var_1()
-> Generator<(Vec<Integer>, Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_1,
        &random_integer_vec_integer_vec_unsigned_triple_gen_var_1,
        &special_random_integer_vec_integer_vec_unsigned_triple_gen_var_1,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64)` as in
// `integer_vec_integer_vec_unsigned_triple_gen_var_1`, where the `Vec`s satisfy the preconditions
// of `mul_to_out_tiny_1`.
pub fn integer_vec_integer_vec_unsigned_triple_gen_var_2()
-> Generator<(Vec<Integer>, Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_2,
        &random_integer_vec_integer_vec_unsigned_triple_gen_var_2,
        &special_random_integer_vec_integer_vec_unsigned_triple_gen_var_2,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64)` as in
// `integer_vec_integer_vec_unsigned_triple_gen_var_1`, where the `Vec`s satisfy the preconditions
// of `mul_to_out_tiny_2`.
pub fn integer_vec_integer_vec_unsigned_triple_gen_var_3()
-> Generator<(Vec<Integer>, Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_3,
        &random_integer_vec_integer_vec_unsigned_triple_gen_var_3,
        &special_random_integer_vec_integer_vec_unsigned_triple_gen_var_3,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64)` where the `Vec`s are nonempty and the `u64` is less than
// the sum of their lengths.
pub fn integer_vec_integer_vec_unsigned_triple_gen_var_4()
-> Generator<(Vec<Integer>, Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_4,
        &random_integer_vec_integer_vec_unsigned_triple_gen_var_4,
        &special_random_integer_vec_integer_vec_unsigned_triple_gen_var_4,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64, u64)` where the `Vec`s are nonempty and the `u64`s satisfy
// `x < y < len`, where `len` is the sum of the `Vec`s' lengths.
pub fn integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1,
        &random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64, u64)` as in
// `integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1`, where the `Vec`s satisfy the
// preconditions of `mul_to_out_tiny_1`.
pub fn integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2()
-> Generator<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2,
        &random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2,
        &special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_2,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64, u64)` as in
// `integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_1`, where the `Vec`s satisfy the
// preconditions of `mul_to_out_tiny_2`.
pub fn integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3()
-> Generator<(Vec<Integer>, Vec<Integer>, u64, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3,
        &random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3,
        &special_random_integer_vec_integer_vec_unsigned_unsigned_quadruple_gen_var_3,
    )
}

// All pairs of nonempty `Vec<Integer>`s of the same length.
pub fn integer_vec_pair_gen_var_4() -> Generator<(Vec<Integer>, Vec<Integer>)> {
    Generator::new(
        &exhaustive_integer_vec_pair_gen_var_4,
        &random_integer_vec_pair_gen_var_4,
        &special_random_integer_vec_pair_gen_var_4,
    )
}

// All `(Vec<Integer>, u64)` where the `Vec` is nonempty and the `u64` is positive and at most the
// `Vec`'s length.
pub fn integer_vec_unsigned_pair_gen_var_4() -> Generator<(Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_unsigned_pair_gen_var_4,
        &random_integer_vec_unsigned_pair_gen_var_4,
        &special_random_integer_vec_unsigned_pair_gen_var_4,
    )
}

// All `(Vec<Integer>, Vec<Integer>, u64)` where the `Vec`s are nonempty and the `u64` is positive
// and at most the length of the shorter.
pub fn integer_vec_integer_vec_unsigned_triple_gen_var_5()
-> Generator<(Vec<Integer>, Vec<Integer>, u64)> {
    Generator::new(
        &exhaustive_integer_vec_integer_vec_unsigned_triple_gen_var_5,
        &random_integer_vec_integer_vec_unsigned_triple_gen_var_5,
        &special_random_integer_vec_integer_vec_unsigned_triple_gen_var_5,
    )
}

// -- IntegerMatrix --

// A matrix paired with each of its positions, row by row.
pub(crate) fn matrix_positions(
    m: IntegerMatrix,
) -> impl Iterator<Item = (IntegerMatrix, usize, usize)> {
    let (height, width) = (usize::exact_from(m.height()), usize::exact_from(m.width()));
    (0..height).flat_map(move |i| {
        let m = m.clone();
        (0..width).map(move |j| (m.clone(), i, j))
    })
}

pub fn integer_matrix_gen() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen,
        &random_integer_matrix_gen,
        &special_random_integer_matrix_gen,
    )
}

// All `IntegerMatrix`s with one more column than rows, whose rows are $n - 1$ vectors of dimension
// $n$.
pub fn integer_matrix_gen_var_5() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_5,
        &random_integer_matrix_gen_var_5,
        &special_random_integer_matrix_gen_var_5,
    )
}

// All `(m, i, j)` with `i` and `j` column indices of `m`.
pub fn integer_matrix_unsigned_unsigned_triple_gen_var_3() -> Generator<(IntegerMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_3,
        &random_integer_matrix_unsigned_unsigned_triple_gen_var_3,
        &special_random_integer_matrix_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(m, i, j)` with `i` and `j` row indices of `m`.
pub fn integer_matrix_unsigned_unsigned_triple_gen_var_2() -> Generator<(IntegerMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_2,
        &random_integer_matrix_unsigned_unsigned_triple_gen_var_2,
        &special_random_integer_matrix_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(m, r1, r2, c1, c2)` such that `r1..r2` and `c1..c2` are the row and column ranges of a
// window of `m`.
pub fn integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> Generator<(IntegerMatrix, u64, u64, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &random_integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &special_random_integer_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
    )
}

// All `(m, w, i, j)` such that `w` fits in `m` with its top-left element in row `i` and column `j`.
pub fn integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(IntegerMatrix, IntegerMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &random_integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_integer_matrix_integer_matrix_unsigned_unsigned_quadruple_gen_var_1,
    )
}

pub fn integer_matrix_natural_matrix_pair_gen() -> Generator<(IntegerMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_natural_matrix_pair_gen,
        &random_integer_matrix_natural_matrix_pair_gen,
        &special_random_integer_matrix_natural_matrix_pair_gen,
    )
}

// All square `IntegerMatrix`s.
pub fn integer_matrix_gen_var_1() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_1,
        &random_integer_matrix_gen_var_1,
        &special_random_integer_matrix_gen_var_1,
    )
}

// All `(IntegerMatrix, u64, u64)` where the matrix is square and the `u64`s are a row index and a
// column index of it.
pub fn integer_matrix_unsigned_unsigned_triple_gen_var_4() -> Generator<(IntegerMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_4,
        &random_integer_matrix_unsigned_unsigned_triple_gen_var_4,
        &special_random_integer_matrix_unsigned_unsigned_triple_gen_var_4,
    )
}

// All square `IntegerMatrix`s of dimension at most 8, small enough for computing permanents by
// summing over permutations.
pub fn integer_matrix_gen_var_4() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_4,
        &random_integer_matrix_gen_var_4,
        &special_random_integer_matrix_gen_var_4,
    )
}

// All square `IntegerMatrix`s of dimension at most 4.
pub fn integer_matrix_gen_var_2() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_2,
        &random_integer_matrix_gen_var_2,
        &special_random_integer_matrix_gen_var_2,
    )
}

// All `IntegerMatrix`s with full column rank: at least as many rows as columns, and rank equal to
// the width.
pub fn integer_matrix_gen_var_3() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_3,
        &random_integer_matrix_gen_var_3,
        &special_random_integer_matrix_gen_var_3,
    )
}

// All `IntegerMatrix`s with full row rank: at most as many rows as columns, and rank equal to the
// height.
pub fn integer_matrix_gen_var_6() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_6,
        &random_integer_matrix_gen_var_6,
        &special_random_integer_matrix_gen_var_6,
    )
}

// Integer-relation (knapsack) matrices: a nonempty first column followed by an identity block.
pub fn integer_matrix_gen_var_7() -> Generator<IntegerMatrix> {
    Generator::new(
        &exhaustive_integer_matrix_gen_var_7,
        &random_integer_matrix_gen_var_7,
        &special_random_integer_matrix_gen_var_7,
    )
}

pub fn integer_matrix_pair_gen() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen,
        &random_integer_matrix_pair_gen,
        &special_random_integer_matrix_pair_gen,
    )
}

pub fn integer_matrix_natural_pair_gen() -> Generator<(IntegerMatrix, Natural)> {
    Generator::new(
        &exhaustive_integer_matrix_natural_pair_gen,
        &random_integer_matrix_natural_pair_gen,
        &special_random_integer_matrix_natural_pair_gen,
    )
}

pub fn integer_matrix_integer_pair_gen() -> Generator<(IntegerMatrix, Integer)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_pair_gen,
        &random_integer_matrix_integer_pair_gen,
        &special_random_integer_matrix_integer_pair_gen,
    )
}

pub fn integer_matrix_triple_gen() -> Generator<(IntegerMatrix, IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_triple_gen,
        &random_integer_matrix_triple_gen,
        &special_random_integer_matrix_triple_gen,
    )
}

// All pairs of `IntegerMatrix`s of the same shape.
pub fn integer_matrix_pair_gen_var_1() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_1,
        &random_integer_matrix_pair_gen_var_1,
        &special_random_integer_matrix_pair_gen_var_1,
    )
}

// All `(IntegerMatrix, IntegerMatrix, Integer)` where the matrices have the same shape.
pub fn integer_matrix_integer_matrix_integer_triple_gen_var_1()
-> Generator<(IntegerMatrix, IntegerMatrix, Integer)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_matrix_integer_triple_gen_var_1,
        &random_integer_matrix_integer_matrix_integer_triple_gen_var_1,
        &special_random_integer_matrix_integer_matrix_integer_triple_gen_var_1,
    )
}

// All pairs of `IntegerMatrix`s of the same width.
pub fn integer_matrix_pair_gen_var_2() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_2,
        &random_integer_matrix_pair_gen_var_2,
        &special_random_integer_matrix_pair_gen_var_2,
    )
}

// All pairs of `IntegerMatrix`s of the same height.
pub fn integer_matrix_pair_gen_var_3() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_3,
        &random_integer_matrix_pair_gen_var_3,
        &special_random_integer_matrix_pair_gen_var_3,
    )
}

// All pairs of `IntegerMatrix`s that can be multiplied: the width of the first is the height of the
// second.
pub fn integer_matrix_pair_gen_var_4() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_4,
        &random_integer_matrix_pair_gen_var_4,
        &special_random_integer_matrix_pair_gen_var_4,
    )
}

// All pairs of `IntegerMatrix`s that can be multiplied, where every element fits in a small `fmpz`
// (has at most 62 significant bits).
pub fn integer_matrix_pair_gen_var_5() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_5,
        &random_integer_matrix_pair_gen_var_5,
        &special_random_integer_matrix_pair_gen_var_5,
    )
}

// All pairs of `IntegerMatrix`s that can be multiplied, where every element has at most 127
// significant bits, so that it fits in a signed double word.
pub fn integer_matrix_pair_gen_var_6() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_6,
        &random_integer_matrix_pair_gen_var_6,
        &special_random_integer_matrix_pair_gen_var_6,
    )
}

// All pairs of `IntegerMatrix`s where the first is square and the second has the same height, as
// for the coefficient matrix and right-hand side of a linear system.
pub fn integer_matrix_pair_gen_var_7() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_7,
        &random_integer_matrix_pair_gen_var_7,
        &special_random_integer_matrix_pair_gen_var_7,
    )
}

// All pairs of `IntegerMatrix`s where the first is square with dimension at most 3 and the second
// has the same height.
pub fn integer_matrix_pair_gen_var_8() -> Generator<(IntegerMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_matrix_pair_gen_var_8,
        &random_integer_matrix_pair_gen_var_8,
        &special_random_integer_matrix_pair_gen_var_8,
    )
}

// All `(IntegerMatrix, IntegerVector)` where the vector's dimension is the height of the matrix.
pub fn integer_matrix_integer_vector_pair_gen_var_2() -> Generator<(IntegerMatrix, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_vector_pair_gen_var_2,
        &random_integer_matrix_integer_vector_pair_gen_var_2,
        &special_random_integer_matrix_integer_vector_pair_gen_var_2,
    )
}

// All `(IntegerMatrix, IntegerVector)` where the vector's dimension is the width of the matrix.
pub fn integer_matrix_integer_vector_pair_gen_var_1() -> Generator<(IntegerMatrix, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_vector_pair_gen_var_1,
        &random_integer_matrix_integer_vector_pair_gen_var_1,
        &special_random_integer_matrix_integer_vector_pair_gen_var_1,
    )
}

// All triples of `IntegerMatrix`s of the same shape.
pub fn integer_matrix_triple_gen_var_1() -> Generator<(IntegerMatrix, IntegerMatrix, IntegerMatrix)>
{
    Generator::new(
        &exhaustive_integer_matrix_triple_gen_var_1,
        &random_integer_matrix_triple_gen_var_1,
        &special_random_integer_matrix_triple_gen_var_1,
    )
}

// All `(m, i, j)` with `i` and `j` any small indices, in or out of range.
pub fn integer_matrix_unsigned_unsigned_triple_gen() -> Generator<(IntegerMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_triple_gen,
        &random_integer_matrix_unsigned_unsigned_triple_gen,
        &special_random_integer_matrix_unsigned_unsigned_triple_gen,
    )
}

// All `(m, i, j)` with `i` a row index and `j` a column index of `m`.
pub fn integer_matrix_unsigned_unsigned_triple_gen_var_1()
-> Generator<(IntegerMatrix, usize, usize)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_unsigned_triple_gen_var_1,
        &random_integer_matrix_unsigned_unsigned_triple_gen_var_1,
        &special_random_integer_matrix_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(m, i)` with `i` a row index of `m`.
pub fn integer_matrix_unsigned_pair_gen_var_2() -> Generator<(IntegerMatrix, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen_var_2,
        &random_integer_matrix_unsigned_pair_gen_var_2,
        &special_random_integer_matrix_unsigned_pair_gen_var_2,
    )
}

// All `(m, r, d)` where `m` is a square `IntegerMatrix`, `r` is one of its row indices, and `d` is
// an `Integer`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn integer_matrix_unsigned_integer_triple_gen_var_1() -> Generator<(IntegerMatrix, u64, Integer)>
{
    Generator::new(
        &exhaustive_integer_matrix_unsigned_integer_triple_gen_var_1,
        &random_integer_matrix_unsigned_integer_triple_gen_var_1,
        &special_random_integer_matrix_unsigned_integer_triple_gen_var_1,
    )
}

// All `(m, i)` with `i` a column index of `m`.
pub fn integer_matrix_unsigned_pair_gen_var_3() -> Generator<(IntegerMatrix, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen_var_3,
        &random_integer_matrix_unsigned_pair_gen_var_3,
        &special_random_integer_matrix_unsigned_pair_gen_var_3,
    )
}

// All `(m, i, v)` with `i` a row index of `m` and `v` a vector whose dimension is the width of `m`.
pub fn integer_matrix_unsigned_integer_vector_triple_gen_var_1()
-> Generator<(IntegerMatrix, u64, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_integer_vector_triple_gen_var_1,
        &random_integer_matrix_unsigned_integer_vector_triple_gen_var_1,
        &special_random_integer_matrix_unsigned_integer_vector_triple_gen_var_1,
    )
}

// All `(m, i, v)` with `i` a column index of `m` and `v` a vector whose dimension is the height of
// `m`.
pub fn integer_matrix_unsigned_integer_vector_triple_gen_var_2()
-> Generator<(IntegerMatrix, u64, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_integer_vector_triple_gen_var_2,
        &random_integer_matrix_unsigned_integer_vector_triple_gen_var_2,
        &special_random_integer_matrix_unsigned_integer_vector_triple_gen_var_2,
    )
}

// -- IntegerVector --

pub fn integer_vector_gen() -> Generator<IntegerVector> {
    Generator::new(
        &exhaustive_integer_vector_gen,
        &random_integer_vector_gen,
        &special_random_integer_vector_gen,
    )
}

// All 3-dimensional `IntegerVector`s.
pub fn integer_vector_gen_var_1() -> Generator<IntegerVector> {
    Generator::new(
        &exhaustive_integer_vector_gen_var_1,
        &random_integer_vector_gen_var_1,
        &special_random_integer_vector_gen_var_1,
    )
}

pub fn integer_vector_pair_gen() -> Generator<(IntegerVector, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_vector_pair_gen,
        &random_integer_vector_pair_gen,
        &special_random_integer_vector_pair_gen,
    )
}

// All indices in [0, dimension).
pub fn integer_vector_unsigned_pair_gen_var_1() -> Generator<(IntegerVector, usize)> {
    Generator::new(
        &exhaustive_integer_vector_unsigned_pair_gen_var_1,
        &random_integer_vector_unsigned_pair_gen_var_1,
        &special_random_integer_vector_unsigned_pair_gen_var_1,
    )
}

// All `(IntegerVector, u64)` pairs, where the `u64` is a small power.
pub fn integer_vector_unsigned_pair_gen_var_2() -> Generator<(IntegerVector, u64)> {
    Generator::new(
        &exhaustive_integer_vector_unsigned_pair_gen_var_2,
        &random_integer_vector_unsigned_pair_gen_var_2,
        &special_random_integer_vector_unsigned_pair_gen_var_2,
    )
}

// All `(IntegerVector, T)` where `T` is unsigned and small.
pub fn integer_vector_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(IntegerVector, T)> {
    Generator::new(
        &exhaustive_integer_vector_unsigned_pair_gen_var_3,
        &random_integer_vector_unsigned_pair_gen_var_3,
        &special_random_integer_vector_unsigned_pair_gen_var_3,
    )
}

// All `(IntegerVector, T)` where `T` is small and signed.
pub fn integer_vector_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(IntegerVector, T)> {
    Generator::new(
        &exhaustive_integer_vector_signed_pair_gen_var_1,
        &random_integer_vector_signed_pair_gen_var_1,
        &special_random_integer_vector_signed_pair_gen_var_1,
    )
}

// All `(IntegerVector, T, RoundingMode)` where `T` is small and unsigned and the triple is a valid
// input to `IntegerVector::entrywise_shr_round`.
pub fn integer_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Generator::new(
        &exhaustive_integer_vector_unsigned_rounding_mode_triple_gen_var_1,
        &random_integer_vector_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_integer_vector_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// All `(IntegerVector, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `IntegerVector::entrywise_shl_round`.
pub fn integer_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shr<T, Output = IntegerVector>,
{
    Generator::new(
        &exhaustive_integer_vector_signed_rounding_mode_triple_gen_var_1,
        &random_integer_vector_signed_rounding_mode_triple_gen_var_1,
        &special_random_integer_vector_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(IntegerVector, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `IntegerVector::entrywise_shr_round`.
pub fn integer_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(IntegerVector, T, RoundingMode)>
where
    IntegerVector: Shl<T, Output = IntegerVector>,
{
    Generator::new(
        &exhaustive_integer_vector_signed_rounding_mode_triple_gen_var_2,
        &random_integer_vector_signed_rounding_mode_triple_gen_var_2,
        &special_random_integer_vector_signed_rounding_mode_triple_gen_var_2,
    )
}

pub fn integer_vector_natural_vector_pair_gen() -> Generator<(IntegerVector, NaturalVector)> {
    Generator::new(
        &exhaustive_integer_vector_natural_vector_pair_gen,
        &random_integer_vector_natural_vector_pair_gen,
        &special_random_integer_vector_natural_vector_pair_gen,
    )
}

pub fn integer_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(IntegerVector, UnsignedVector<T>)> {
    Generator::new(
        &exhaustive_integer_vector_unsigned_vector_pair_gen,
        &random_integer_vector_unsigned_vector_pair_gen,
        &special_random_integer_vector_unsigned_vector_pair_gen,
    )
}

pub fn integer_vector_triple_gen() -> Generator<(IntegerVector, IntegerVector, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_vector_triple_gen,
        &random_integer_vector_triple_gen,
        &special_random_integer_vector_triple_gen,
    )
}

// All pairs of `IntegerVector`s of the same dimension.
pub fn integer_vector_pair_gen_var_1() -> Generator<(IntegerVector, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_vector_pair_gen_var_1,
        &random_integer_vector_pair_gen_var_1,
        &special_random_integer_vector_pair_gen_var_1,
    )
}

// All `(IntegerVector, IntegerVector, Integer)` where the vectors have the same dimension.
pub fn integer_vector_integer_vector_integer_triple_gen_var_1()
-> Generator<(IntegerVector, IntegerVector, Integer)> {
    Generator::new(
        &exhaustive_integer_vector_integer_vector_integer_triple_gen_var_1,
        &random_integer_vector_integer_vector_integer_triple_gen_var_1,
        &special_random_integer_vector_integer_vector_integer_triple_gen_var_1,
    )
}

// All `(IntegerVector, IntegerVector, Integer, u64)` where the vectors have the same dimension and
// the `u64` is small.
pub fn integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1()
-> Generator<(IntegerVector, IntegerVector, Integer, u64)> {
    Generator::new(
        &exhaustive_integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1,
        &random_integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1,
        &special_random_integer_vector_integer_vector_integer_unsigned_quadruple_gen_var_1,
    )
}

// All triples of `IntegerVector`s of the same dimension.
pub fn integer_vector_triple_gen_var_1() -> Generator<(IntegerVector, IntegerVector, IntegerVector)>
{
    Generator::new(
        &exhaustive_integer_vector_triple_gen_var_1,
        &random_integer_vector_triple_gen_var_1,
        &special_random_integer_vector_triple_gen_var_1,
    )
}

// All pairs of 3-dimensional `IntegerVector`s.
pub fn integer_vector_pair_gen_var_2() -> Generator<(IntegerVector, IntegerVector)> {
    Generator::new(
        &exhaustive_integer_vector_pair_gen_var_2,
        &random_integer_vector_pair_gen_var_2,
        &special_random_integer_vector_pair_gen_var_2,
    )
}

// All triples of 3-dimensional `IntegerVector`s.
pub fn integer_vector_triple_gen_var_2() -> Generator<(IntegerVector, IntegerVector, IntegerVector)>
{
    Generator::new(
        &exhaustive_integer_vector_triple_gen_var_2,
        &random_integer_vector_triple_gen_var_2,
        &special_random_integer_vector_triple_gen_var_2,
    )
}

// -- NaturalMatrix --

// A matrix paired with each of its positions, row by row.
pub(crate) fn natural_matrix_positions(
    m: NaturalMatrix,
) -> impl Iterator<Item = (NaturalMatrix, usize, usize)> {
    let (height, width) = (usize::exact_from(m.height()), usize::exact_from(m.width()));
    (0..height).flat_map(move |i| {
        let m = m.clone();
        (0..width).map(move |j| (m.clone(), i, j))
    })
}

pub fn natural_matrix_gen() -> Generator<NaturalMatrix> {
    Generator::new(
        &exhaustive_natural_matrix_gen,
        &random_natural_matrix_gen,
        &special_random_natural_matrix_gen,
    )
}

// All `(m, i, j)` with `i` and `j` column indices of `m`.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_4() -> Generator<(NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_4,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_4,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_4,
    )
}

// All `(m, i, j)` with `i` and `j` row indices of `m`.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_3() -> Generator<(NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_3,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_3,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(m, r1, r2, c1, c2)` such that `r1..r2` and `c1..c2` are the row and column ranges of a
// window of `m`.
pub fn natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> Generator<(NaturalMatrix, u64, u64, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &random_natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &special_random_natural_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
    )
}

// All `(m, w, i, j)` such that `w` fits in `m` with its top-left element in row `i` and column `j`.
pub fn natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, u64)` pairs, where the `u64` is a small power.
pub fn natural_matrix_unsigned_pair_gen() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen,
        &random_natural_matrix_unsigned_pair_gen,
        &special_random_natural_matrix_unsigned_pair_gen,
    )
}

// All `(NaturalMatrix, u64)` pairs, where the matrix is square and the `u64` is a small power.
pub fn natural_matrix_unsigned_pair_gen_var_7() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_7,
        &random_natural_matrix_unsigned_pair_gen_var_7,
        &special_random_natural_matrix_unsigned_pair_gen_var_7,
    )
}

// All `(IntegerMatrix, u64)` pairs, where the `u64` is a small power.
pub fn integer_matrix_unsigned_pair_gen() -> Generator<(IntegerMatrix, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen,
        &random_integer_matrix_unsigned_pair_gen,
        &special_random_integer_matrix_unsigned_pair_gen,
    )
}

// All `(IntegerMatrix, u64)` pairs, where the matrix is square and the `u64` is a small power.
pub fn integer_matrix_unsigned_pair_gen_var_5() -> Generator<(IntegerMatrix, u64)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen_var_5,
        &random_integer_matrix_unsigned_pair_gen_var_5,
        &special_random_integer_matrix_unsigned_pair_gen_var_5,
    )
}

pub fn natural_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, T)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_1,
        &random_natural_matrix_unsigned_pair_gen_var_1,
        &special_random_natural_matrix_unsigned_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, T)` where `T` is unsigned and small.
pub fn natural_matrix_unsigned_pair_gen_var_5<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, T)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_5,
        &random_natural_matrix_unsigned_pair_gen_var_5,
        &special_random_natural_matrix_unsigned_pair_gen_var_5,
    )
}

// All `(NaturalMatrix, T)` where `T` is small and signed.
pub fn natural_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(NaturalMatrix, T)> {
    Generator::new(
        &exhaustive_natural_matrix_signed_pair_gen_var_1,
        &random_natural_matrix_signed_pair_gen_var_1,
        &special_random_natural_matrix_signed_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, T, RoundingMode)` where `T` is small and unsigned and the triple is a valid
// input to `NaturalMatrix::entrywise_shr_round`.
pub fn natural_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Generator::new(
        &exhaustive_natural_matrix_unsigned_rounding_mode_triple_gen_var_1,
        &random_natural_matrix_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_natural_matrix_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `NaturalMatrix::entrywise_shl_round`.
pub fn natural_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shr<T, Output = NaturalMatrix>,
{
    Generator::new(
        &exhaustive_natural_matrix_signed_rounding_mode_triple_gen_var_1,
        &random_natural_matrix_signed_rounding_mode_triple_gen_var_1,
        &special_random_natural_matrix_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `NaturalMatrix::entrywise_shr_round`.
pub fn natural_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(NaturalMatrix, T, RoundingMode)>
where
    NaturalMatrix: Shl<T, Output = NaturalMatrix>,
{
    Generator::new(
        &exhaustive_natural_matrix_signed_rounding_mode_triple_gen_var_2,
        &random_natural_matrix_signed_rounding_mode_triple_gen_var_2,
        &special_random_natural_matrix_signed_rounding_mode_triple_gen_var_2,
    )
}

pub fn integer_matrix_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(IntegerMatrix, T)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen_var_1,
        &random_integer_matrix_unsigned_pair_gen_var_1,
        &special_random_integer_matrix_unsigned_pair_gen_var_1,
    )
}

// All `(IntegerMatrix, T)` where `T` is unsigned and small.
pub fn integer_matrix_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>()
-> Generator<(IntegerMatrix, T)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_pair_gen_var_4,
        &random_integer_matrix_unsigned_pair_gen_var_4,
        &special_random_integer_matrix_unsigned_pair_gen_var_4,
    )
}

// All `(IntegerMatrix, T)` where `T` is small and signed.
pub fn integer_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(IntegerMatrix, T)> {
    Generator::new(
        &exhaustive_integer_matrix_signed_pair_gen_var_1,
        &random_integer_matrix_signed_pair_gen_var_1,
        &special_random_integer_matrix_signed_pair_gen_var_1,
    )
}

// All `(IntegerMatrix, T, RoundingMode)` where `T` is small and unsigned and the triple is a valid
// input to `IntegerMatrix::entrywise_shr_round`.
pub fn integer_matrix_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Generator::new(
        &exhaustive_integer_matrix_unsigned_rounding_mode_triple_gen_var_1,
        &random_integer_matrix_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_integer_matrix_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// All `(IntegerMatrix, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `IntegerMatrix::entrywise_shl_round`.
pub fn integer_matrix_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shr<T, Output = IntegerMatrix>,
{
    Generator::new(
        &exhaustive_integer_matrix_signed_rounding_mode_triple_gen_var_1,
        &random_integer_matrix_signed_rounding_mode_triple_gen_var_1,
        &special_random_integer_matrix_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(IntegerMatrix, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `IntegerMatrix::entrywise_shr_round`.
pub fn integer_matrix_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(IntegerMatrix, T, RoundingMode)>
where
    IntegerMatrix: Shl<T, Output = IntegerMatrix>,
{
    Generator::new(
        &exhaustive_integer_matrix_signed_rounding_mode_triple_gen_var_2,
        &random_integer_matrix_signed_rounding_mode_triple_gen_var_2,
        &special_random_integer_matrix_signed_rounding_mode_triple_gen_var_2,
    )
}

// The `Natural` is positive.
pub fn natural_matrix_natural_pair_gen_var_1() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_1,
        &random_natural_matrix_natural_pair_gen_var_1,
        &special_random_natural_matrix_natural_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, Natural)` where every element of the matrix is less than the `Natural`.
pub fn natural_matrix_natural_pair_gen_var_2() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_2,
        &random_natural_matrix_natural_pair_gen_var_2,
        &special_random_natural_matrix_natural_pair_gen_var_2,
    )
}

// All `(NaturalMatrix, Natural)` where the matrix is square and every element of the matrix is less
// than the `Natural`.
pub fn natural_matrix_natural_pair_gen_var_3() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_3,
        &random_natural_matrix_natural_pair_gen_var_3,
        &special_random_natural_matrix_natural_pair_gen_var_3,
    )
}

// All `(NaturalMatrix, Natural)` where the matrix is square with dimension at most 8 and every
// element of the matrix is less than the `Natural`.
pub fn natural_matrix_natural_pair_gen_var_9() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_9,
        &random_natural_matrix_natural_pair_gen_var_9,
        &special_random_natural_matrix_natural_pair_gen_var_9,
    )
}

// All `(NaturalMatrix, u64, u64, Natural)` where the matrix is square, the `u64`s are a row index
// and a column index of it, and the matrix's elements are less than the `Natural`.
pub fn natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, u64, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1,
        &random_natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1,
        &special_random_natural_matrix_unsigned_unsigned_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, Natural)` where every element of the matrix is less than the `Natural`, with
// the random modes choosing moduli of the form `2^a * 3^b * 5^c * k` for small `k`, which have
// repeated prime factors and often more than 64 bits.
pub fn natural_matrix_natural_pair_gen_var_4() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_2,
        &random_natural_matrix_natural_pair_gen_var_4,
        &special_random_natural_matrix_natural_pair_gen_var_4,
    )
}

// All `(NaturalMatrix, Natural)` where the matrix has one more column than rows and every element
// of the matrix is less than the `Natural`.
pub fn natural_matrix_natural_pair_gen_var_10() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_10,
        &random_natural_matrix_natural_pair_gen_var_10,
        &special_random_natural_matrix_natural_pair_gen_var_10,
    )
}

// Primes of more than 64 bits, for generating moduli for operations that need a prime modulus: the
// first prime above 2^k for k in 64, 65, 70, 80, 96, 100, 127, 128, 160, 192, 200, 256, and 300,
// and the Mersenne prime 2^127 - 1. (Malachite cannot test `Natural`s for primality, so random
// large primes cannot be generated.)
pub const LARGE_PRIMES: [&str; 14] = [
    "18446744073709551629",
    "36893488147419103363",
    "1180591620717411303449",
    "1208925819614629174706189",
    "79228162514264337593543950397",
    "1267650600228229401496703205653",
    "170141183460469231731687303715884105727",
    "170141183460469231731687303715884105757",
    "340282366920938463463374607431768211507",
    "1461501637330902918203684832716283019655932542983",
    "6277101735386680763835789423207666416102355444464034513029",
    "1606938044258990275541962092341162602522202993782792835301611",
    "115792089237316195423570985008687907853269984665640564039457584007913129640233",
    "2037035976334486086268445688409378161051468393665936250636140449354381299763336706183397533",
];

// All `(NaturalMatrix, Natural)` where the `Natural` is prime and every element of the matrix is
// less than it. The large primes are those of `LARGE_PRIMES`.
pub fn natural_matrix_natural_pair_gen_var_5() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_5,
        &random_natural_matrix_natural_pair_gen_var_5,
        &special_random_natural_matrix_natural_pair_gen_var_5,
    )
}

// All `(NaturalMatrix, Natural)` where the matrix is square, the `Natural` is prime, and every
// element of the matrix is less than it. The large primes are those of `LARGE_PRIMES`.
pub fn natural_matrix_natural_pair_gen_var_6() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_6,
        &random_natural_matrix_natural_pair_gen_var_6,
        &special_random_natural_matrix_natural_pair_gen_var_6,
    )
}

// The `Natural` is positive and divides every element of the matrix.
pub fn natural_matrix_natural_pair_gen_var_7() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_7,
        &random_natural_matrix_natural_pair_gen_var_7,
        &special_random_natural_matrix_natural_pair_gen_var_7,
    )
}

// All `(NaturalMatrix, Natural)` where the `Natural` is greater than 2 and every element of the
// matrix is less than it.
pub fn natural_matrix_natural_pair_gen_var_8() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen_var_8,
        &random_natural_matrix_natural_pair_gen_var_8,
        &special_random_natural_matrix_natural_pair_gen_var_8,
    )
}

// All `(NaturalMatrix, NaturalMatrix, u64)` where the matrices have the same shape and every
// element is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_matrix_unsigned_triple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_1,
        &random_natural_matrix_natural_matrix_unsigned_triple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, NaturalMatrix, u64)` where the matrices have the same shape
// and every element is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_natural_matrix_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices have the same shape and every
// element is less than the `Natural`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_1,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices can be multiplied (the width of
// the first is the height of the second) and every element is less than the `Natural`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_2()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_2,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_2,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_2,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices may have any shapes and every
// element is less than the `Natural`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_3()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_3,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_3,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_3,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the first matrix is square, the second has
// the same height, every element is less than the `Natural`, and the diagonal elements of the first
// matrix are coprime to the `Natural`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_4()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_4,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_4,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_4,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices have the same height, the
// `Natural` is prime, and every element is less than it. The large primes are those of
// `LARGE_PRIMES`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_5()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_5,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_5,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_5,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices have the same height, the
// `Natural` is prime, every element is less than it, and the second matrix is the product of the
// first and some matrix modulo the `Natural`, so that a solution of the system exists. The large
// primes are those of `LARGE_PRIMES`.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_6()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_6,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_6,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_6,
    )
}

// All `(NaturalMatrix, NaturalMatrix, NaturalMatrix, Natural)` where the matrices have the same
// shape and every element is less than the `Natural`.
pub fn natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1,
        &random_natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_natural_matrix_natural_quadruple_gen_var_1,
    )
}

// The `Natural` is positive.
pub fn integer_matrix_natural_pair_gen_var_1() -> Generator<(IntegerMatrix, Natural)> {
    Generator::new(
        &exhaustive_integer_matrix_natural_pair_gen_var_1,
        &random_integer_matrix_natural_pair_gen_var_1,
        &special_random_integer_matrix_natural_pair_gen_var_1,
    )
}

// The `Integer` is nonzero.
pub fn integer_matrix_integer_pair_gen_var_1() -> Generator<(IntegerMatrix, Integer)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_pair_gen_var_1,
        &random_integer_matrix_integer_pair_gen_var_1,
        &special_random_integer_matrix_integer_pair_gen_var_1,
    )
}

// The `Integer` is nonzero and divides every element of the matrix.
pub fn integer_matrix_integer_pair_gen_var_2() -> Generator<(IntegerMatrix, Integer)> {
    Generator::new(
        &exhaustive_integer_matrix_integer_pair_gen_var_2,
        &random_integer_matrix_integer_pair_gen_var_2,
        &special_random_integer_matrix_integer_pair_gen_var_2,
    )
}

pub fn natural_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, UnsignedMatrix<T>)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_matrix_pair_gen,
        &random_natural_matrix_unsigned_matrix_pair_gen,
        &special_random_natural_matrix_unsigned_matrix_pair_gen,
    )
}

pub fn integer_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(IntegerMatrix, UnsignedMatrix<T>)> {
    Generator::new(
        &exhaustive_integer_matrix_unsigned_matrix_pair_gen,
        &random_integer_matrix_unsigned_matrix_pair_gen,
        &special_random_integer_matrix_unsigned_matrix_pair_gen,
    )
}

// All square `NaturalMatrix`s.
pub fn natural_matrix_gen_var_1() -> Generator<NaturalMatrix> {
    Generator::new(
        &exhaustive_natural_matrix_gen_var_1,
        &random_natural_matrix_gen_var_1,
        &special_random_natural_matrix_gen_var_1,
    )
}

// All `(NaturalMatrix, u64, u64)` where the matrix is square and the `u64`s are a row index and a
// column index of it.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_6() -> Generator<(NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_6,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_6,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_6,
    )
}

// All square `NaturalMatrix`s of dimension at most 8, small enough for computing permanents by
// summing over permutations.
pub fn natural_matrix_gen_var_2() -> Generator<NaturalMatrix> {
    Generator::new(
        &exhaustive_natural_matrix_gen_var_2,
        &random_natural_matrix_gen_var_2,
        &special_random_natural_matrix_gen_var_2,
    )
}

pub fn natural_matrix_pair_gen() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen,
        &random_natural_matrix_pair_gen,
        &special_random_natural_matrix_pair_gen,
    )
}

pub fn natural_matrix_natural_pair_gen() -> Generator<(NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_pair_gen,
        &random_natural_matrix_natural_pair_gen,
        &special_random_natural_matrix_natural_pair_gen,
    )
}

// All `(NaturalMatrix, Natural, u64)` where every element of the matrix, and the `Natural`, is less
// than 2 to the power of the `u64`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn natural_matrix_natural_unsigned_triple_gen_var_1() -> Generator<(NaturalMatrix, Natural, u64)>
{
    Generator::new(
        &exhaustive_natural_matrix_natural_unsigned_triple_gen_var_1,
        &random_natural_matrix_natural_unsigned_triple_gen_var_1,
        &special_random_natural_matrix_natural_unsigned_triple_gen_var_1,
    )
}

// All `(a, r, d, pow)` where `a` is a square `NaturalMatrix`, `r` is one of its row indices, and
// every element of `a`, and `d`, is less than `2^pow`.
pub fn natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, u64, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_unsigned_natural_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, Natural, Natural)` where every element of the matrix, and the first
// `Natural`, is less than the second.
pub fn natural_matrix_natural_natural_triple_gen_var_1()
-> Generator<(NaturalMatrix, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_natural_triple_gen_var_1,
        &random_natural_matrix_natural_natural_triple_gen_var_1,
        &special_random_natural_matrix_natural_natural_triple_gen_var_1,
    )
}

// All `(a, r, d, m)` where `a` is a square `NaturalMatrix`, `r` is one of its row indices, and
// every element of `a`, and `d`, is less than `m`.
pub fn natural_matrix_unsigned_natural_natural_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, u64, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_natural_quadruple_gen_var_1,
        &random_natural_matrix_unsigned_natural_natural_quadruple_gen_var_1,
        &special_random_natural_matrix_unsigned_natural_natural_quadruple_gen_var_1,
    )
}

pub fn natural_matrix_triple_gen() -> Generator<(NaturalMatrix, NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_triple_gen,
        &random_natural_matrix_triple_gen,
        &special_random_natural_matrix_triple_gen,
    )
}

// All pairs of `NaturalMatrix`s of the same shape.
pub fn natural_matrix_pair_gen_var_1() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_1,
        &random_natural_matrix_pair_gen_var_1,
        &special_random_natural_matrix_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural)` where the matrices have the same shape.
pub fn natural_matrix_natural_matrix_natural_triple_gen_var_7()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_triple_gen_var_7,
        &random_natural_matrix_natural_matrix_natural_triple_gen_var_7,
        &special_random_natural_matrix_natural_matrix_natural_triple_gen_var_7,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural, Natural)` where the matrices have the same shape and
// every element of both, and the first `Natural`, is less than the second `Natural`.
pub fn natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1,
        &random_natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_natural_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, Natural, u64)` where the matrices have the same shape and
// every element of both, and the `Natural`, is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalMatrix, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_matrix_natural_unsigned_quadruple_gen_var_1,
    )
}

// All pairs of `NaturalMatrix`s of the same width.
pub fn natural_matrix_pair_gen_var_2() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_2,
        &random_natural_matrix_pair_gen_var_2,
        &special_random_natural_matrix_pair_gen_var_2,
    )
}

// All pairs of `NaturalMatrix`s of the same height.
pub fn natural_matrix_pair_gen_var_3() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_3,
        &random_natural_matrix_pair_gen_var_3,
        &special_random_natural_matrix_pair_gen_var_3,
    )
}

// All pairs of `NaturalMatrix`s that can be multiplied: the width of the first is the height of the
// second.
pub fn natural_matrix_pair_gen_var_4() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_4,
        &random_natural_matrix_pair_gen_var_4,
        &special_random_natural_matrix_pair_gen_var_4,
    )
}

// All pairs of `NaturalMatrix`s that can be multiplied, where every element fits in a small `fmpz`
// (has at most 62 significant bits).
pub fn natural_matrix_pair_gen_var_5() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_5,
        &random_natural_matrix_pair_gen_var_5,
        &special_random_natural_matrix_pair_gen_var_5,
    )
}

// All pairs of `NaturalMatrix`s that can be multiplied, where every element has at most 128
// significant bits, so that it fits in a double word.
pub fn natural_matrix_pair_gen_var_6() -> Generator<(NaturalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_natural_matrix_pair_gen_var_6,
        &random_natural_matrix_pair_gen_var_6,
        &special_random_natural_matrix_pair_gen_var_6,
    )
}

// All `(NaturalMatrix, NaturalVector)` where the vector's dimension is the height of the matrix.
pub fn natural_matrix_natural_vector_pair_gen_var_2() -> Generator<(NaturalMatrix, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_pair_gen_var_2,
        &random_natural_matrix_natural_vector_pair_gen_var_2,
        &special_random_natural_matrix_natural_vector_pair_gen_var_2,
    )
}

// All `(NaturalMatrix, NaturalVector, Natural)` where the vector's dimension is the height of the
// matrix and every element is less than the `Natural`.
pub fn natural_matrix_natural_vector_natural_triple_gen_var_2()
-> Generator<(NaturalMatrix, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_natural_triple_gen_var_2,
        &random_natural_matrix_natural_vector_natural_triple_gen_var_2,
        &special_random_natural_matrix_natural_vector_natural_triple_gen_var_2,
    )
}

// All `(NaturalMatrix, NaturalVector, u64)` where the vector's dimension is the height of the
// matrix and every element is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_vector_unsigned_triple_gen_var_2()
-> Generator<(NaturalMatrix, NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_unsigned_triple_gen_var_2,
        &random_natural_matrix_natural_vector_unsigned_triple_gen_var_2,
        &special_random_natural_matrix_natural_vector_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalMatrix, NaturalVector)` where the vector's dimension is the width of the matrix.
pub fn natural_matrix_natural_vector_pair_gen_var_1() -> Generator<(NaturalMatrix, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_pair_gen_var_1,
        &random_natural_matrix_natural_vector_pair_gen_var_1,
        &special_random_natural_matrix_natural_vector_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalVector, Natural)` where the vector's dimension is the width of the
// matrix and every element is less than the `Natural`.
pub fn natural_matrix_natural_vector_natural_triple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_natural_triple_gen_var_1,
        &random_natural_matrix_natural_vector_natural_triple_gen_var_1,
        &special_random_natural_matrix_natural_vector_natural_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalVector, u64)` where the vector's dimension is the width of the matrix
// and every element is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_vector_unsigned_triple_gen_var_1()
-> Generator<(NaturalMatrix, NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_vector_unsigned_triple_gen_var_1,
        &random_natural_matrix_natural_vector_unsigned_triple_gen_var_1,
        &special_random_natural_matrix_natural_vector_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, NaturalMatrix, u64)` where the matrices can be multiplied (the width of the
// first is the height of the second) and every element is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_matrix_unsigned_triple_gen_var_2()
-> Generator<(NaturalMatrix, NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_2,
        &random_natural_matrix_natural_matrix_unsigned_triple_gen_var_2,
        &special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalMatrix, NaturalMatrix, u64)` where every element of the matrices, which may have any
// shapes, is less than 2 to the power of the `u64`.
pub fn natural_matrix_natural_matrix_unsigned_triple_gen_var_3()
-> Generator<(NaturalMatrix, NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_matrix_unsigned_triple_gen_var_3,
        &random_natural_matrix_natural_matrix_unsigned_triple_gen_var_3,
        &special_random_natural_matrix_natural_matrix_unsigned_triple_gen_var_3,
    )
}

// All triples of `NaturalMatrix`s of the same shape.
pub fn natural_matrix_triple_gen_var_1() -> Generator<(NaturalMatrix, NaturalMatrix, NaturalMatrix)>
{
    Generator::new(
        &exhaustive_natural_matrix_triple_gen_var_1,
        &random_natural_matrix_triple_gen_var_1,
        &special_random_natural_matrix_triple_gen_var_1,
    )
}

// All `(m, i, j)` with `i` and `j` any small indices, in or out of range.
pub fn natural_matrix_unsigned_unsigned_triple_gen() -> Generator<(NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen,
        &random_natural_matrix_unsigned_unsigned_triple_gen,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen,
    )
}

// All `(m, i, j)` with `i` a row index and `j` a column index of `m`.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_1()
-> Generator<(NaturalMatrix, usize, usize)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_1,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_1,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalMatrix, T, u64)` where the matrix's elements are less than 2 to the power of the
// `u64`, and the `T` is small and unsigned.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, T, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_2,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_2,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalMatrix, T, Natural)` where the matrix's elements are less than the `Natural`, and
// the `T` is small and unsigned.
pub fn natural_matrix_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalMatrix, T, Natural)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_triple_gen_var_1,
        &random_natural_matrix_unsigned_natural_triple_gen_var_1,
        &special_random_natural_matrix_unsigned_natural_triple_gen_var_1,
    )
}

// All `(m, i)` with `i` a row index of `m`.
pub fn natural_matrix_unsigned_pair_gen_var_2() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_2,
        &random_natural_matrix_unsigned_pair_gen_var_2,
        &special_random_natural_matrix_unsigned_pair_gen_var_2,
    )
}

// All `(m, i)` with `i` a column index of `m`.
pub fn natural_matrix_unsigned_pair_gen_var_3() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_3,
        &random_natural_matrix_unsigned_pair_gen_var_3,
        &special_random_natural_matrix_unsigned_pair_gen_var_3,
    )
}

// All `(NaturalMatrix, u64)` where every element of the matrix is less than 2 to the power of the
// `u64`.
pub fn natural_matrix_unsigned_pair_gen_var_4() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_4,
        &random_natural_matrix_unsigned_pair_gen_var_4,
        &special_random_natural_matrix_unsigned_pair_gen_var_4,
    )
}

// All `(NaturalMatrix, u64)` where the matrix has one more column than rows and every element is
// less than 2 to the power of the `u64`.
pub fn natural_matrix_unsigned_pair_gen_var_9() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_9,
        &random_natural_matrix_unsigned_pair_gen_var_9,
        &special_random_natural_matrix_unsigned_pair_gen_var_9,
    )
}

// All `(NaturalMatrix, u64)` where the matrix is square and every element is less than 2 to the
// power of the `u64`.
pub fn natural_matrix_unsigned_pair_gen_var_6() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_6,
        &random_natural_matrix_unsigned_pair_gen_var_6,
        &special_random_natural_matrix_unsigned_pair_gen_var_6,
    )
}

// All `(NaturalMatrix, u64)` where the matrix is square with dimension at most 8 and every element
// is less than 2 to the power of the `u64`.
pub fn natural_matrix_unsigned_pair_gen_var_8() -> Generator<(NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_pair_gen_var_8,
        &random_natural_matrix_unsigned_pair_gen_var_8,
        &special_random_natural_matrix_unsigned_pair_gen_var_8,
    )
}

// All `(NaturalMatrix, u64, u64, u64)` where the matrix is square, the first two `u64`s are a row
// index and a column index of it, and the matrix's elements are less than 2 to the power of the
// last `u64`.
pub fn natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, u64, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_unsigned_unsigned_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalMatrix, u64, u64)` where the matrix is square and its elements are less than 2 to
// the power of the last `u64`.
pub fn natural_matrix_unsigned_unsigned_triple_gen_var_5() -> Generator<(NaturalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_unsigned_triple_gen_var_5,
        &random_natural_matrix_unsigned_unsigned_triple_gen_var_5,
        &special_random_natural_matrix_unsigned_unsigned_triple_gen_var_5,
    )
}

// All `(NaturalMatrix, u64, Natural)` where the matrix is square and its elements are less than the
// `Natural`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn natural_matrix_unsigned_natural_triple_gen_var_2() -> Generator<(NaturalMatrix, u64, Natural)>
{
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_triple_gen_var_2,
        &random_natural_matrix_unsigned_natural_triple_gen_var_2,
        &special_random_natural_matrix_unsigned_natural_triple_gen_var_2,
    )
}

// All `(m, i, v)` with `i` a row index of `m` and `v` a vector whose dimension is the width of `m`.
pub fn natural_matrix_unsigned_natural_vector_triple_gen_var_1()
-> Generator<(NaturalMatrix, u64, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_vector_triple_gen_var_1,
        &random_natural_matrix_unsigned_natural_vector_triple_gen_var_1,
        &special_random_natural_matrix_unsigned_natural_vector_triple_gen_var_1,
    )
}

// All `(m, i, v)` with `i` a column index of `m` and `v` a vector whose dimension is the height of
// `m`.
pub fn natural_matrix_unsigned_natural_vector_triple_gen_var_2()
-> Generator<(NaturalMatrix, u64, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_matrix_unsigned_natural_vector_triple_gen_var_2,
        &random_natural_matrix_unsigned_natural_vector_triple_gen_var_2,
        &special_random_natural_matrix_unsigned_natural_vector_triple_gen_var_2,
    )
}

// -- NaturalVector --

pub fn natural_vector_gen() -> Generator<NaturalVector> {
    Generator::new(
        &exhaustive_natural_vector_gen,
        &random_natural_vector_gen,
        &special_random_natural_vector_gen,
    )
}

pub fn natural_vector_pair_gen() -> Generator<(NaturalVector, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_vector_pair_gen,
        &random_natural_vector_pair_gen,
        &special_random_natural_vector_pair_gen,
    )
}

// All indices in [0, dimension).
pub fn natural_vector_unsigned_pair_gen_var_1() -> Generator<(NaturalVector, usize)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen_var_1,
        &random_natural_vector_unsigned_pair_gen_var_1,
        &special_random_natural_vector_unsigned_pair_gen_var_1,
    )
}

// All `(NaturalVector, u64)` pairs, where the `u64` is a small power.
pub fn natural_vector_unsigned_pair_gen_var_2() -> Generator<(NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen_var_2,
        &random_natural_vector_unsigned_pair_gen_var_2,
        &special_random_natural_vector_unsigned_pair_gen_var_2,
    )
}

// The `Natural` is positive.
pub fn natural_vector_natural_pair_gen_var_1() -> Generator<(NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_pair_gen_var_1,
        &random_natural_vector_natural_pair_gen_var_1,
        &special_random_natural_vector_natural_pair_gen_var_1,
    )
}

// All `(NaturalVector, Natural, RoundingMode)` where the `Natural` is nonzero and the triple is a
// valid input to `NaturalVector::entrywise_div_round`.
pub fn natural_vector_natural_rounding_mode_triple_gen_var_1()
-> Generator<(NaturalVector, Natural, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_vector_natural_rounding_mode_triple_gen_var_1,
        &random_natural_vector_natural_rounding_mode_triple_gen_var_1,
        &special_random_natural_vector_natural_rounding_mode_triple_gen_var_1,
    )
}

// The `Natural` is positive and divides every element of the vector.
pub fn natural_vector_natural_pair_gen_var_3() -> Generator<(NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_pair_gen_var_3,
        &random_natural_vector_natural_pair_gen_var_3,
        &special_random_natural_vector_natural_pair_gen_var_3,
    )
}

pub fn natural_vector_natural_pair_gen() -> Generator<(NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_pair_gen,
        &random_natural_vector_natural_pair_gen,
        &special_random_natural_vector_natural_pair_gen,
    )
}

// The `Natural` is positive.
pub fn integer_vector_natural_pair_gen_var_1() -> Generator<(IntegerVector, Natural)> {
    Generator::new(
        &exhaustive_integer_vector_natural_pair_gen_var_1,
        &random_integer_vector_natural_pair_gen_var_1,
        &special_random_integer_vector_natural_pair_gen_var_1,
    )
}

// The `Integer` is nonzero.
pub fn integer_vector_integer_pair_gen_var_1() -> Generator<(IntegerVector, Integer)> {
    Generator::new(
        &exhaustive_integer_vector_integer_pair_gen_var_1,
        &random_integer_vector_integer_pair_gen_var_1,
        &special_random_integer_vector_integer_pair_gen_var_1,
    )
}

// All `(IntegerVector, Integer, RoundingMode)` where the `Integer` is nonzero and the triple is a
// valid input to `IntegerVector::entrywise_div_round`.
pub fn integer_vector_integer_rounding_mode_triple_gen_var_1()
-> Generator<(IntegerVector, Integer, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_vector_integer_rounding_mode_triple_gen_var_1,
        &random_integer_vector_integer_rounding_mode_triple_gen_var_1,
        &special_random_integer_vector_integer_rounding_mode_triple_gen_var_1,
    )
}

// The `Integer` is nonzero and divides every element of the vector.
pub fn integer_vector_integer_pair_gen_var_2() -> Generator<(IntegerVector, Integer)> {
    Generator::new(
        &exhaustive_integer_vector_integer_pair_gen_var_2,
        &random_integer_vector_integer_pair_gen_var_2,
        &special_random_integer_vector_integer_pair_gen_var_2,
    )
}

pub fn integer_vector_integer_pair_gen() -> Generator<(IntegerVector, Integer)> {
    Generator::new(
        &exhaustive_integer_vector_integer_pair_gen,
        &random_integer_vector_integer_pair_gen,
        &special_random_integer_vector_integer_pair_gen,
    )
}

pub fn integer_vector_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(IntegerVector, T)> {
    Generator::new(
        &exhaustive_integer_vector_unsigned_pair_gen,
        &random_integer_vector_unsigned_pair_gen,
        &special_random_integer_vector_unsigned_pair_gen,
    )
}

pub fn natural_vector_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(NaturalVector, T)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen,
        &random_natural_vector_unsigned_pair_gen,
        &special_random_natural_vector_unsigned_pair_gen,
    )
}

// All `(NaturalVector, Natural)` where every element of the vector is less than the `Natural`.
pub fn natural_vector_natural_pair_gen_var_2() -> Generator<(NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_pair_gen_var_2,
        &random_natural_vector_natural_pair_gen_var_2,
        &special_random_natural_vector_natural_pair_gen_var_2,
    )
}

// All `(NaturalVector, u64)` where every element of the vector is less than 2 to the power of the
// `u64`.
pub fn natural_vector_unsigned_pair_gen_var_3() -> Generator<(NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen_var_3,
        &random_natural_vector_unsigned_pair_gen_var_3,
        &special_random_natural_vector_unsigned_pair_gen_var_3,
    )
}

// All `(NaturalVector, u64)` where the vector has dimension 3 and every element of the vector is
// less than 2 to the power of the `u64`.
pub fn natural_vector_unsigned_pair_gen_var_5() -> Generator<(NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen_var_5,
        &random_natural_vector_unsigned_pair_gen_var_5,
        &special_random_natural_vector_unsigned_pair_gen_var_5,
    )
}

// All `(NaturalVector, T)` where `T` is unsigned and small.
pub fn natural_vector_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>()
-> Generator<(NaturalVector, T)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_pair_gen_var_4,
        &random_natural_vector_unsigned_pair_gen_var_4,
        &special_random_natural_vector_unsigned_pair_gen_var_4,
    )
}

// All `(NaturalVector, T)` where `T` is small and signed.
pub fn natural_vector_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(NaturalVector, T)> {
    Generator::new(
        &exhaustive_natural_vector_signed_pair_gen_var_1,
        &random_natural_vector_signed_pair_gen_var_1,
        &special_random_natural_vector_signed_pair_gen_var_1,
    )
}

// All `(NaturalVector, T, RoundingMode)` where `T` is small and unsigned and the triple is a valid
// input to `NaturalVector::entrywise_shr_round`.
pub fn natural_vector_unsigned_rounding_mode_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Generator::new(
        &exhaustive_natural_vector_unsigned_rounding_mode_triple_gen_var_1,
        &random_natural_vector_unsigned_rounding_mode_triple_gen_var_1,
        &special_random_natural_vector_unsigned_rounding_mode_triple_gen_var_1,
    )
}

// All `(NaturalVector, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `NaturalVector::entrywise_shl_round`.
pub fn natural_vector_signed_rounding_mode_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shr<T, Output = NaturalVector>,
{
    Generator::new(
        &exhaustive_natural_vector_signed_rounding_mode_triple_gen_var_1,
        &random_natural_vector_signed_rounding_mode_triple_gen_var_1,
        &special_random_natural_vector_signed_rounding_mode_triple_gen_var_1,
    )
}

// All `(NaturalVector, T, RoundingMode)` where `T` is small and signed and the triple is a valid
// input to `NaturalVector::entrywise_shr_round`.
pub fn natural_vector_signed_rounding_mode_triple_gen_var_2<T: PrimitiveSigned>()
-> Generator<(NaturalVector, T, RoundingMode)>
where
    NaturalVector: Shl<T, Output = NaturalVector>,
{
    Generator::new(
        &exhaustive_natural_vector_signed_rounding_mode_triple_gen_var_2,
        &random_natural_vector_signed_rounding_mode_triple_gen_var_2,
        &special_random_natural_vector_signed_rounding_mode_triple_gen_var_2,
    )
}

pub fn natural_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(NaturalVector, UnsignedVector<T>)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_vector_pair_gen,
        &random_natural_vector_unsigned_vector_pair_gen,
        &special_random_natural_vector_unsigned_vector_pair_gen,
    )
}

pub fn natural_vector_triple_gen() -> Generator<(NaturalVector, NaturalVector, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_vector_triple_gen,
        &random_natural_vector_triple_gen,
        &special_random_natural_vector_triple_gen,
    )
}

// All pairs of `NaturalVector`s of the same dimension.
pub fn natural_vector_pair_gen_var_1() -> Generator<(NaturalVector, NaturalVector)> {
    Generator::new(
        &exhaustive_natural_vector_pair_gen_var_1,
        &random_natural_vector_pair_gen_var_1,
        &special_random_natural_vector_pair_gen_var_1,
    )
}

// All triples of `NaturalVector`s of the same dimension.
pub fn natural_vector_triple_gen_var_1() -> Generator<(NaturalVector, NaturalVector, NaturalVector)>
{
    Generator::new(
        &exhaustive_natural_vector_triple_gen_var_1,
        &random_natural_vector_triple_gen_var_1,
        &special_random_natural_vector_triple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, u64)` where the vectors have the same dimension and every
// element of both is less than 2 to the power of the `u64`.
pub fn natural_vector_natural_vector_unsigned_triple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_unsigned_triple_gen_var_1,
        &random_natural_vector_natural_vector_unsigned_triple_gen_var_1,
        &special_random_natural_vector_natural_vector_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, u64)` where the vectors have dimension 3 and every element of
// both is less than 2 to the power of the `u64`.
pub fn natural_vector_natural_vector_unsigned_triple_gen_var_2()
-> Generator<(NaturalVector, NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_unsigned_triple_gen_var_2,
        &random_natural_vector_natural_vector_unsigned_triple_gen_var_2,
        &special_random_natural_vector_natural_vector_unsigned_triple_gen_var_2,
    )
}

// All `(NaturalVector, NaturalVector, Natural, u64)` where the vectors have the same dimension and
// every element of both, and the `Natural`, is less than 2 to the power of the `u64`.
pub fn natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1,
        &random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural, u64, u64)` where the vectors have the same
// dimension, every element of both, and the `Natural`, is less than 2 to the power of the last
// `u64`, and the first `u64` is small.
pub fn natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, Natural, u64, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1,
        &random_natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_unsigned_unsigned_quintuple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural, u64)` where the vectors have the same dimension and
// the `u64` is small.
pub fn natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2()
-> Generator<(NaturalVector, NaturalVector, Natural, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2,
        &random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2,
        &special_random_natural_vector_natural_vector_natural_unsigned_quadruple_gen_var_2,
    )
}

// All `(NaturalVector, Natural, u64)` where every element of the vector, and the `Natural`, is less
// than 2 to the power of the `u64`.
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn natural_vector_natural_unsigned_triple_gen_var_1() -> Generator<(NaturalVector, Natural, u64)>
{
    Generator::new(
        &exhaustive_natural_vector_natural_unsigned_triple_gen_var_1,
        &random_natural_vector_natural_unsigned_triple_gen_var_1,
        &special_random_natural_vector_natural_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalVector, Natural, Natural)` where every element of the vector, and the first
// `Natural`, is less than the second `Natural`.
pub fn natural_vector_natural_natural_triple_gen_var_1()
-> Generator<(NaturalVector, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_natural_triple_gen_var_1,
        &random_natural_vector_natural_natural_triple_gen_var_1,
        &special_random_natural_vector_natural_natural_triple_gen_var_1,
    )
}

// All `(NaturalVector, T, u64)` where the vector's elements are less than 2 to the power of the
// `u64`, and the `T` is small and unsigned.
pub fn natural_vector_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalVector, T, u64)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_unsigned_triple_gen_var_1,
        &random_natural_vector_unsigned_unsigned_triple_gen_var_1,
        &special_random_natural_vector_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(NaturalVector, T, Natural)` where the vector's elements are less than the `Natural`, and
// the `T` is small and unsigned.
pub fn natural_vector_unsigned_natural_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(NaturalVector, T, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_unsigned_natural_triple_gen_var_1,
        &random_natural_vector_unsigned_natural_triple_gen_var_1,
        &special_random_natural_vector_unsigned_natural_triple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, NaturalVector, u64)` where the vectors have the same
// dimension and every element of all three is less than 2 to the power of the `u64`.
pub fn natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, NaturalVector, u64)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1,
        &random_natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_vector_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural)` where the vectors have the same dimension and every
// element of both is less than the `Natural`.
pub fn natural_vector_natural_vector_natural_triple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_triple_gen_var_1,
        &random_natural_vector_natural_vector_natural_triple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_triple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural)` where the vectors have dimension 3 and every
// element of both is less than the `Natural`.
pub fn natural_vector_natural_vector_natural_triple_gen_var_3()
-> Generator<(NaturalVector, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_triple_gen_var_3,
        &random_natural_vector_natural_vector_natural_triple_gen_var_3,
        &special_random_natural_vector_natural_vector_natural_triple_gen_var_3,
    )
}

// All `(NaturalVector, Natural)` where the vector has dimension 3 and every element of it is less
// than the `Natural`.
pub fn natural_vector_natural_pair_gen_var_4() -> Generator<(NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_pair_gen_var_4,
        &random_natural_vector_natural_pair_gen_var_4,
        &special_random_natural_vector_natural_pair_gen_var_4,
    )
}

// All `(NaturalVector, NaturalVector, Natural, Natural)` where the vectors have the same dimension
// and every element of both, and the first `Natural`, is less than the second `Natural`.
pub fn natural_vector_natural_vector_natural_natural_quadruple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1,
        &random_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural, u64, Natural)` where the vectors have the same
// dimension, every element of both, and the first `Natural`, is less than the second `Natural`, and
// the `u64` is small.
pub fn natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, Natural, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1,
        &random_natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_unsigned_natural_quintuple_gen_var_1,
    )
}

// All `(NaturalVector, NaturalVector, Natural)` where the vectors have the same dimension.
pub fn natural_vector_natural_vector_natural_triple_gen_var_2()
-> Generator<(NaturalVector, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_triple_gen_var_2,
        &random_natural_vector_natural_vector_natural_triple_gen_var_2,
        &special_random_natural_vector_natural_vector_natural_triple_gen_var_2,
    )
}

// All `(NaturalVector, NaturalVector, NaturalVector, Natural)` where the vectors have the same
// dimension and every element of all three is less than the `Natural`.
pub fn natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1()
-> Generator<(NaturalVector, NaturalVector, NaturalVector, Natural)> {
    Generator::new(
        &exhaustive_natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1,
        &random_natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1,
        &special_random_natural_vector_natural_vector_natural_vector_natural_quadruple_gen_var_1,
    )
}

// -- Vec<Natural> --

pub fn natural_vec_gen() -> Generator<Vec<Natural>> {
    Generator::new(
        &exhaustive_natural_vec_gen,
        &random_natural_vec_gen,
        &special_random_natural_vec_gen,
    )
}

pub fn natural_vec_gen_nrm() -> Generator<(Vec<BigUint>, Vec<rug::Integer>, Vec<Natural>)> {
    Generator::new(
        &|| natural_vec_nrm(exhaustive_natural_vec_gen()),
        &|config| natural_vec_nrm(random_natural_vec_gen(config)),
        &|config| natural_vec_nrm(special_random_natural_vec_gen(config)),
    )
}

// -- (Vec<Natural>, Integer) --

// All `(Vec<Natural>, Integer)` where the `Natural`s are positive.
pub fn natural_vec_integer_pair_gen_var_1() -> Generator<(Vec<Natural>, Integer)> {
    Generator::new(
        &exhaustive_natural_vec_integer_pair_gen_var_1,
        &random_natural_vec_integer_pair_gen_var_1,
        &special_random_natural_vec_integer_pair_gen_var_1,
    )
}

// -- (Vec<Natural>, Natural) --

// All `(Vec<Natural>, Natural)` where the second element of the pair is `Large` and every element
// of the `Vec` is smaller than that second element.
pub fn natural_vec_natural_pair_gen_var_1() -> Generator<(Vec<Natural>, Natural)> {
    Generator::new(
        &exhaustive_natural_vec_natural_pair_gen_var_1,
        &random_natural_vec_natural_pair_gen_var_1,
        &special_random_natural_vec_natural_pair_gen_var_3,
    )
}

// All `(Vec<Natural>, Natural)` where the second element of the pair is at least 2, and every
// element of the `Vec` is smaller than the second element of the pair.
pub fn natural_vec_natural_pair_gen_var_2() -> Generator<(Vec<Natural>, Natural)> {
    Generator::new(
        &exhaustive_natural_vec_natural_pair_gen_var_2,
        &random_natural_vec_natural_pair_gen_var_2,
        &striped_random_natural_vec_natural_pair_gen_var_4,
    )
}

// All `(Vec<Natural>, Natural)` where the second element of the pair is `Large`.
pub fn natural_vec_natural_pair_gen_var_3() -> Generator<(Vec<Natural>, Natural)> {
    Generator::new(
        &exhaustive_natural_vec_natural_pair_gen_var_3,
        &random_natural_vec_natural_pair_gen_var_3,
        &special_random_natural_vec_natural_pair_gen_var_1,
    )
}

// All `(Vec<Natural>, Natural)` where the second element of the pair is at least 2.
pub fn natural_vec_natural_pair_gen_var_4() -> Generator<(Vec<Natural>, Natural)> {
    Generator::new(
        &exhaustive_natural_vec_natural_pair_gen_var_4,
        &random_natural_vec_natural_pair_gen_var_4,
        &special_random_natural_vec_natural_pair_gen_var_2,
    )
}

// -- (Vec<Natural>, Vec<Natural>) --

// All `(Vec<Natural>, Vec<Natural>)` that are valid `(moduli, values)` inputs to
// `Natural::multi_crt` with a usable moduli list: the moduli are pairwise coprime and at least 2,
// the lists are nonempty and of equal length, and the values are reduced modulo their moduli.
pub fn natural_vec_pair_gen_var_1() -> Generator<(Vec<Natural>, Vec<Natural>)> {
    Generator::new(
        &exhaustive_natural_vec_pair_gen_var_1,
        &random_natural_vec_pair_gen_var_1,
        &special_random_natural_vec_pair_gen_var_1,
    )
}

// -- (Vec<Natural>, PrimitiveUnsigned) --

// All `(Vec<Natural>, u64)`, where the `u64` is positive and each `Natural` in the `Vec` is less
// than 2 to the power of the `u64`.
pub fn natural_vec_unsigned_pair_gen_var_1() -> Generator<(Vec<Natural>, u64)> {
    Generator::new(
        &exhaustive_natural_vec_unsigned_pair_gen_var_1,
        &random_natural_vec_unsigned_pair_gen_var_1,
        &special_random_natural_vec_unsigned_pair_gen_var_1,
    )
}

// All `(Vec<Natural>, T)`, where the `T` is small and positive.
pub fn natural_vec_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Vec<Natural>, T)> {
    Generator::new(
        &exhaustive_natural_vec_primitive_int_pair_gen_var_1,
        &random_natural_vec_unsigned_pair_gen_var_2,
        &special_random_natural_vec_unsigned_pair_gen_var_2,
    )
}

// -- Vec<PrimitiveUnsigned> --

// vars 1 through 4 are in malachite-base.

// All `Vec<Limb>` that are nonempty and represent a `Natural` divisible by 3.
pub fn unsigned_vec_gen_var_5() -> Generator<Vec<Limb>> {
    Generator::new(
        &exhaustive_unsigned_vec_gen_var_5,
        &random_unsigned_vec_gen_var_1,
        &special_random_unsigned_vec_gen_var_5,
    )
}

// var 6 is in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Natural) --

// All `(Vec<Limb>, Natural)` where the `Limb`s are pairwise-coprime moduli that are at least 2 —
// valid inputs to `CrtComb::new` — and the `Natural` may be any size.
pub fn unsigned_vec_natural_pair_gen_var_1() -> Generator<(Vec<Limb>, Natural)> {
    Generator::new(
        &exhaustive_unsigned_vec_natural_pair_gen_var_1,
        &random_unsigned_vec_natural_pair_gen_var_1,
        &special_random_unsigned_vec_natural_pair_gen_var_1,
    )
}

// -- (Vec<PrimitiveUnsigned>, NaturalVector) --

// All `(Vec<Limb>, NaturalVector)` where the `Limb`s are pairwise-coprime moduli that are at least
// 2, so that the vector's elements can be reduced modulo them and combined again.
pub fn unsigned_vec_natural_vector_pair_gen_var_1() -> Generator<(Vec<Limb>, NaturalVector)> {
    Generator::new(
        &exhaustive_unsigned_vec_natural_vector_pair_gen_var_1,
        &random_unsigned_vec_natural_vector_pair_gen_var_1,
        &special_random_unsigned_vec_natural_vector_pair_gen_var_1,
    )
}

// All `(Vec<Limb>, IntegerVector)` where the `Limb`s are pairwise-coprime moduli that are at least
// 2, so that the vector's elements can be reduced modulo them and combined again.
pub fn unsigned_vec_integer_vector_pair_gen_var_1() -> Generator<(Vec<Limb>, IntegerVector)> {
    Generator::new(
        &exhaustive_unsigned_vec_integer_vector_pair_gen_var_1,
        &random_unsigned_vec_integer_vector_pair_gen_var_1,
        &special_random_unsigned_vec_integer_vector_pair_gen_var_1,
    )
}

// All `(Vec<Limb>, NaturalMatrix)` where the `Limb`s are pairwise-coprime moduli that are at least
// 2, so that the matrix's elements can be reduced modulo them and combined again.
pub fn unsigned_vec_natural_matrix_pair_gen_var_1() -> Generator<(Vec<Limb>, NaturalMatrix)> {
    Generator::new(
        &exhaustive_unsigned_vec_natural_matrix_pair_gen_var_1,
        &random_unsigned_vec_natural_matrix_pair_gen_var_1,
        &special_random_unsigned_vec_natural_matrix_pair_gen_var_1,
    )
}

// All `(Vec<Limb>, IntegerMatrix)` where the `Limb`s are pairwise-coprime moduli that are at least
// 2, so that the matrix's elements can be reduced modulo them and combined again.
pub fn unsigned_vec_integer_matrix_pair_gen_var_1() -> Generator<(Vec<Limb>, IntegerMatrix)> {
    Generator::new(
        &exhaustive_unsigned_vec_integer_matrix_pair_gen_var_1,
        &random_unsigned_vec_integer_matrix_pair_gen_var_1,
        &special_random_unsigned_vec_integer_matrix_pair_gen_var_1,
    )
}

// All `(NaturalMatrix, Natural, UnsignedMatrix<Limb>, Limb)` where the matrices have the same
// shape, the moduli are positive, the first matrix's elements are reduced modulo the `Natural`, and
// the second matrix's elements are less than the `Limb`. The moduli need not be coprime.
pub fn natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    Generator::new(
        &exhaustive_natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
        &random_natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
        &special_random_natural_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
    )
}

// All `(IntegerMatrix, Natural, UnsignedMatrix<Limb>, Limb)` where the matrices have the same
// shape, the moduli are positive, the first matrix's elements are at least the negative of the
// `Natural` and less than it, and the second matrix's elements are less than the `Limb`. The moduli
// need not be coprime.
pub fn integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1()
-> Generator<(IntegerMatrix, Natural, UnsignedMatrix<Limb>, Limb)> {
    Generator::new(
        &exhaustive_integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
        &random_integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
        &special_random_integer_matrix_natural_unsigned_matrix_unsigned_quadruple_gen_var_1,
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

// vars 1 through 3 are in malachite-base

// All `(Vec<T>, T>)` where `T` is unsigned, the `Vec` has at least two elements, and the `T` is
// greater than 1 and exactly convertible to the unsigned type `U`.
pub fn unsigned_vec_unsigned_pair_gen_var_4<
    T: PrimitiveUnsigned + SaturatingFrom<U>,
    U: PrimitiveUnsigned,
>() -> Generator<(Vec<T>, T)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_pair_gen_var_4::<T, U>,
        &random_unsigned_vec_unsigned_pair_gen_var_8::<T, U>,
        &special_random_unsigned_vec_unsigned_pair_gen_var_4::<T, U>,
    )
}

// vars 5 through 20 are in malachite-base

// All `(Vec<Limb>, u64)` where the `u64` is small and `limbs_slice_clear_bit_neg` applied to the
// `Vec` and `u64` doesn't panic.
pub fn unsigned_vec_unsigned_pair_gen_var_21() -> Generator<(Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_pair_gen_var_18,
        &random_unsigned_vec_unsigned_pair_gen_var_9,
        &special_random_unsigned_vec_unsigned_pair_gen_var_18,
    )
}

// vars 22 through 28 are in malachite-base.

// All `(Vec<Limb>, Limb)` where the `Vec` is nonempty and represents a `Natural` divisible by the
// `Limb`, and the `Limb` is positive.
pub fn unsigned_vec_unsigned_pair_gen_var_29() -> Generator<(Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_pair_gen_var_19,
        &random_unsigned_vec_unsigned_pair_gen_var_10,
        &special_random_unsigned_vec_unsigned_pair_gen_var_26,
    )
}

// All `(Vec<Limb>, u64)` where the `u64` is small, the `Vec` ends with a nonzero element, and the
// number of significant bits of the `Vec` is less than or equal to the `u64`.
pub fn unsigned_vec_unsigned_pair_gen_var_30() -> Generator<(Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_pair_gen_var_20,
        &random_unsigned_vec_unsigned_pair_gen_var_11,
        &special_random_unsigned_vec_unsigned_pair_gen_var_27,
    )
}

// vars 31 through 34 are in malachite-base.

// All `(Vec<Limb>, Limb)` where the `Vec` is nonempty and its first element is odd, and the `Limb`
// is odd, greater than 1, and less than `Limb::MAX`.
pub fn unsigned_vec_unsigned_pair_gen_var_35() -> Generator<(Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_pair_gen_var_35,
        &random_unsigned_vec_unsigned_pair_gen_var_35,
        &special_random_unsigned_vec_unsigned_pair_gen_var_35,
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, PrimitiveUnsigned) --

// vars 1 through 5 are in malachite-base

// All `(Vec<Limb>, Limb, Limb)`s where both `Limb`s are positive, the `Vec` contains at least two
// elements, its last element is nonzero, and the first `Limb` is not equal to the second `Limb` mod
// the `Natural` represented by the `Vec`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_6() -> Generator<(Vec<Limb>, Limb, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_6,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_1,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_6,
    )
}

// vars 7 through 8 are in malachite-base.

// All `(Vec<Limb>, Limb, Limb)`s where the first `Limb` is a factor of `Limb::MAX`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_9() -> Generator<(Vec<Limb>, Limb, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_9,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_2,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_9,
    )
}

// var 10 is in malachite-base.

// All triples of `(Vec<Limb>, Limb, Limb)` that are valid inputs to `limbs_eq_limb_mod_limb`, such
// that `limbs_eq_limb_mod_limb` would return `true`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_11() -> Generator<(Vec<Limb>, Limb, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_11,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_4,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_11,
    )
}

// All triples of `(Vec<Limb>, Limb, Limb)` that are valid inputs to `limbs_eq_limb_mod_limb`, such
// that `limbs_eq_limb_mod_limb` would return `false`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_12() -> Generator<(Vec<Limb>, Limb, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_12,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_5,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_12,
    )
}

// All `(Vec<Limb>, u64, u64)`s `(out, b, e)` where `out` is nonempty, `b` is in [2, 62], and `e` is
// positive. This is the input for `limbs_float_exp(&mut out, b, e as i64)`; in the random and
// special-random modes the length of `out` is set to bracket the number of limbs needed to hold `b
// ^ e`, so both the exact and inexact paths of `limbs_float_exp` are exercised.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_17() -> Generator<(Vec<Limb>, u64, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_17,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_9,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_22,
    )
}

// var 13 is in malachite-base.

// All `(Vec<Limb>, T, u64)` where `T` is unsigned, the `u64` is small, and the number of
// significant bits of both the `Vec` and the `Limb` are less than or equal to the `u64`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_14<T: PrimitiveUnsigned>()
-> Generator<(Vec<Limb>, T, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_14,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_6,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_14,
    )
}

// All `(Vec<Limb>, T, u64)` where `T` is unsigned, the `Vec` is nonempty, the `u64` is small, and
// the number of significant bits of both the `Vec` and the `Limb` are less than or equal to the
// `u64`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_15<T: PrimitiveUnsigned>()
-> Generator<(Vec<Limb>, T, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_15,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_7,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_14,
    )
}

// All `(Vec<Limb>, T, u64)` where `T` is unsigned, the `u64` is small and positive, and the number
// of significant bits of both the `Vec` and the `Limb` are less than or equal to the `u64`.
pub fn unsigned_vec_unsigned_unsigned_triple_gen_var_16<T: PrimitiveUnsigned>()
-> Generator<(Vec<Limb>, T, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_triple_gen_var_16,
        &random_unsigned_vec_unsigned_unsigned_triple_gen_var_8,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_16,
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>) --

// All `(Vec<T>, u64, Vec<Limb>)` that are valid inputs to `limbs_to_digits_small_base`.
pub fn unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Vec<T>, u64, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_1,
    )
}

// All triples of `(Vec<Limb>, Limb, Vec<Limb>)` that are valid inputs to
// `limbs_pos_eq_neg_limb_mod`, such that `limbs_pos_eq_neg_limb_mod` would return `true`.
pub fn unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2()
-> Generator<(Vec<Limb>, Limb, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_2,
    )
}

// All triples of `(Vec<Limb>, Limb, Vec<Limb>)` that are valid inputs to
// `limbs_pos_eq_neg_limb_mod`, such that `limbs_pos_eq_neg_limb_mod` would return `false`.
pub fn unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3()
-> Generator<(Vec<Limb>, Limb, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_3,
    )
}

// All triples of `(Vec<Limb>, Limb, Vec<Limb>)` that are valid inputs to `limbs_eq_limb_mod`, such
// that `limbs_eq_limb_mod` would return `true`.
pub fn unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4()
-> Generator<(Vec<Limb>, Limb, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_4,
    )
}

// All triples of `(Vec<Limb>, Limb, Vec<Limb>)` that are valid inputs to `limbs_eq_limb_mod`, such
// that `limbs_eq_limb_mod` would return `false`.
pub fn unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5()
-> Generator<(Vec<Limb>, Limb, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_5,
    )
}

// -- (Vec<PrimitiveUnsigned>, PrimitiveUnsigned, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

// All `(Vec<T>, usize, Vec<Limb>, u64)` that are valid inputs to
// `limbs_to_digits_small_base_basecase`.
pub fn unsigned_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Vec<T>, usize, Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1,
        &random_primitive_int_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1,
        &special_random_unsigned_vec_unsigned_unsigned_vec_unsigned_quadruple_gen_var_1,
    )
}

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>) --

// vars 1 through 9 are in malachite-base.

// All `(Vec<Limb>, Vec<Limb>)` where each `Vec` has length at least 2 and ends in a nonzero value,
// the first `Vec` represents an integer at least as large as the second, and the first elements of
// each `Vec` are not both even.
pub fn unsigned_vec_pair_gen_var_10() -> Generator<(Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_11,
        &random_primitive_int_vec_pair_gen_var_9,
        &special_random_unsigned_vec_pair_gen_var_11,
    )
}

// vars 11 through 12 are in malachite-base.

// All `(Vec<Limb>, Vec<Limb>)` where the first `Vec` is at least as long as the second and the
// second `Vec` is nonempty and represents a `Natural` divisible by 3.
pub fn unsigned_vec_pair_gen_var_13() -> Generator<(Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_14,
        &random_unsigned_vec_pair_gen_var_3,
        &special_random_unsigned_vec_pair_gen_var_14,
    )
}

// All `(Vec<Limb>, Vec<Limb>)` that are valid inputs to `limbs_div_exact`.
pub fn unsigned_vec_pair_gen_var_14() -> Generator<(Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_15,
        &random_unsigned_vec_pair_gen_var_4,
        &special_random_unsigned_vec_pair_gen_var_15,
    )
}

// vars 15 through 16 are in malachite-base.

// All `(Vec<Limb>, Vec<Limb>)` that are valid inputs to `limbs_div_exact` and `limbs_divisible_by`.
pub fn unsigned_vec_pair_gen_var_17() -> Generator<(Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_18,
        &random_primitive_int_vec_pair_gen_var_14,
        &special_random_unsigned_vec_pair_gen_var_18,
    )
}

// vars 18 through 20 are in malachite-base.

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_low_basecase`.
pub fn unsigned_vec_pair_gen_var_21<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_22,
        &random_primitive_int_vec_pair_gen_var_16,
        &special_random_unsigned_vec_pair_gen_var_22,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_basecase`.
pub fn unsigned_vec_pair_gen_var_22<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_23,
        &random_primitive_int_vec_pair_gen_var_17,
        &special_random_unsigned_vec_pair_gen_var_23,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_toom_2`.
pub fn unsigned_vec_pair_gen_var_23<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_24,
        &random_primitive_int_vec_pair_gen_var_18,
        &special_random_unsigned_vec_pair_gen_var_24,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_toom_3`.
pub fn unsigned_vec_pair_gen_var_24<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_25,
        &random_primitive_int_vec_pair_gen_var_19,
        &special_random_unsigned_vec_pair_gen_var_25,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_toom_4`.
pub fn unsigned_vec_pair_gen_var_25<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_26,
        &random_primitive_int_vec_pair_gen_var_20,
        &special_random_unsigned_vec_pair_gen_var_26,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to both
// `limbs_square_to_out_toom_3` and `limbs_square_to_out_toom_4`.
pub fn unsigned_vec_pair_gen_var_26<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_27,
        &random_primitive_int_vec_pair_gen_var_21,
        &special_random_unsigned_vec_pair_gen_var_27,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_toom_6`.
pub fn unsigned_vec_pair_gen_var_27<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_28,
        &random_primitive_int_vec_pair_gen_var_22,
        &special_random_unsigned_vec_pair_gen_var_28,
    )
}

// All `(Vec<T>, Vec<T>)` where `T` is unsigned and `out` and `xs` are valid inputs to
// `limbs_square_to_out_toom_8`.
pub fn unsigned_vec_pair_gen_var_28<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>)> {
    Generator::new(
        &exhaustive_unsigned_vec_pair_gen_var_29,
        &random_primitive_int_vec_pair_gen_var_23,
        &special_random_unsigned_vec_pair_gen_var_29,
    )
}

// vars 31 to 32 are in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, PrimitiveUnsigned) --

// var 1 is in malachite-base

// All `(Vec<U>, Vec<T>, u64)` that are valid, `Some`-returning inputs to
// `limbs_from_digits_small_base_basecase`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> Generator<(Vec<U>, Vec<T>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2,
        &random_primitive_int_vec_unsigned_vec_unsigned_triple_gen_var_1,
        &special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2,
    )
}

// All `(Vec<U>, Vec<T>, u64)` that are inputs to `limbs_from_digits_small_base_basecase`,
// regardless of whether they return `Some` or `None`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3<
    T: PrimitiveUnsigned,
    U: PrimitiveUnsigned,
>() -> Generator<(Vec<U>, Vec<T>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3,
        &random_primitive_int_vec_unsigned_vec_unsigned_triple_gen_var_2,
        &special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3,
    )
}

// vars 4 through 6 are in malachite-base.

// All triples of `(Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_pos_eq_neg_mod_limb`, such that `limbs_pos_eq_neg_mod_limb` would return `true`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_2,
        &special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7,
    )
}

// All triples of `(Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_pos_eq_neg_mod_limb`, such that `limbs_pos_eq_neg_mod_limb` would return `false`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_8()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_8,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_3,
        &special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_8,
    )
}

// vars 9 through 13 are in malachite-base.

// All `(Vec<T>, Vec<T>, T)` where `T` is unsigned and positive, the first `Vec` is at least as long
// as the second, and the second `Vec` is nonempty and represents a `Natural` divisible by the
// `Limb`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_14()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_14,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_4,
        &special_random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_14,
    )
}

// All triples of `(Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to `limbs_eq_limb_mod`, such
// that `limbs_eq_limb_mod` would return `true`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_15()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_15,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_5,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_15,
    )
}

// All triples of `(Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to `limbs_eq_limb_mod`, such
// that `limbs_eq_limb_mod` would return `false`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_16()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_16,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_6,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_16,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to `limbs_mod_schoolbook`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_17()
-> Generator<(Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_17,
        &random_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_7,
        &special_random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_17,
    )
}

// All `(Vec<Limb>, Vec<Limb>, u64)` where the `u64` is small and the number of significant bits of
// both `Vec`s are less than or equal to the `u64`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_18()
-> Generator<(Vec<Limb>, Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_18,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_7,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_18,
    )
}

// All `(Vec<Limb>, Vec<Limb>, u64)` where the `u64` is small, the first `Vec` is at least as long
// as the second, and the number of significant bits of both `Vec`s are less than or equal to the
// `u64`.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_19()
-> Generator<(Vec<Limb>, Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_19,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_8,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_19,
    )
}

// All `(Vec<Limb>, Vec<Limb>, u64)` where the `u64` is small, the number of significant bits of
// both `Vec`s are less than or equal to the `u64`, and both `Vec`s end with a nonzero value.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_20()
-> Generator<(Vec<Limb>, Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_20,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_9,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_20,
    )
}

// All `(Vec<Limb>, Vec<Limb>, u64)` that are valid inputs to `limbs_mod_power_of_2_pow`, and where
// the `u64` is small.
pub fn unsigned_vec_unsigned_vec_unsigned_triple_gen_var_21()
-> Generator<(Vec<Limb>, Vec<Limb>, u64)> {
    Generator::new(
        &exhaustive_unsigned_vec_unsigned_vec_unsigned_triple_gen_var_21,
        &random_unsigned_vec_unsigned_unsigned_vec_triple_gen_var_10,
        &special_random_unsigned_vec_unsigned_unsigned_triple_gen_var_21,
    )
}

// vars 22 through 23 are in malachite-base.

// -- (Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned>, Vec<PrimitiveUnsigned> --

// vars 1 through 3 are in malachite-base

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_22`.
pub fn unsigned_vec_triple_gen_var_4<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_4,
        &random_primitive_int_vec_triple_gen_var_4,
        &special_random_unsigned_vec_triple_gen_var_4,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_32`.
pub fn unsigned_vec_triple_gen_var_5<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_5,
        &random_primitive_int_vec_triple_gen_var_5,
        &special_random_unsigned_vec_triple_gen_var_5,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_33`.
pub fn unsigned_vec_triple_gen_var_6<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_6,
        &random_primitive_int_vec_triple_gen_var_6,
        &special_random_unsigned_vec_triple_gen_var_6,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_42`.
pub fn unsigned_vec_triple_gen_var_7<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_7,
        &random_primitive_int_vec_triple_gen_var_7,
        &special_random_unsigned_vec_triple_gen_var_7,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_43`.
pub fn unsigned_vec_triple_gen_var_8<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_8,
        &random_primitive_int_vec_triple_gen_var_8,
        &special_random_unsigned_vec_triple_gen_var_8,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_44`.
pub fn unsigned_vec_triple_gen_var_9<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_9,
        &random_primitive_int_vec_triple_gen_var_9,
        &special_random_unsigned_vec_triple_gen_var_9,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_52`.
pub fn unsigned_vec_triple_gen_var_10<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_10,
        &random_primitive_int_vec_triple_gen_var_10,
        &special_random_unsigned_vec_triple_gen_var_10,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_53`.
pub fn unsigned_vec_triple_gen_var_11<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_11,
        &random_primitive_int_vec_triple_gen_var_11,
        &special_random_unsigned_vec_triple_gen_var_11,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_54`.
pub fn unsigned_vec_triple_gen_var_12<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_12,
        &random_primitive_int_vec_triple_gen_var_12,
        &special_random_unsigned_vec_triple_gen_var_12,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_62`.
pub fn unsigned_vec_triple_gen_var_13<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_13,
        &random_primitive_int_vec_triple_gen_var_13,
        &special_random_unsigned_vec_triple_gen_var_13,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_63`.
pub fn unsigned_vec_triple_gen_var_14<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_14,
        &random_primitive_int_vec_triple_gen_var_14,
        &special_random_unsigned_vec_triple_gen_var_14,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_6h`.
pub fn unsigned_vec_triple_gen_var_15<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_15,
        &random_primitive_int_vec_triple_gen_var_15,
        &special_random_unsigned_vec_triple_gen_var_15,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_8h`.
pub fn unsigned_vec_triple_gen_var_16<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_16,
        &random_primitive_int_vec_triple_gen_var_16,
        &special_random_unsigned_vec_triple_gen_var_16,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_33`, and
// where the second and third `Vec`s have the same length.
pub fn unsigned_vec_triple_gen_var_18<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_18,
        &random_primitive_int_vec_triple_gen_var_18,
        &special_random_unsigned_vec_triple_gen_var_18,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_6h`, and
// where the second and third `Vec`s have the same length.
pub fn unsigned_vec_triple_gen_var_19<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_19,
        &random_primitive_int_vec_triple_gen_var_19,
        &special_random_unsigned_vec_triple_gen_var_19,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to `limbs_mul_greater_to_out_toom_8h`, and
// where the second and third `Vec`s have the same length.
pub fn unsigned_vec_triple_gen_var_20<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_20,
        &random_primitive_int_vec_triple_gen_var_20,
        &special_random_unsigned_vec_triple_gen_var_20,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to both `limbs_mul_greater_to_out_toom_32`
// and `limbs_mul_greater_to_out_toom_43`.
pub fn unsigned_vec_triple_gen_var_22<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_22,
        &random_primitive_int_vec_triple_gen_var_22,
        &special_random_unsigned_vec_triple_gen_var_22,
    )
}

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to both `limbs_mul_greater_to_out_toom_42`
// and `limbs_mul_greater_to_out_toom_53`.
pub fn unsigned_vec_triple_gen_var_23<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_23,
        &random_primitive_int_vec_triple_gen_var_23,
        &special_random_unsigned_vec_triple_gen_var_23,
    )
}

// vars 24 through 36 are in malachite-base

// All triples of `Vec<Limb>` that meet the preconditions for `limbs_eq_mod`, where the `Natural`
// represented by the first `Vec` is equal to the negative of `Natural` represented by the second
// `Vec` mod the `Natural` represented by the third `Vec`.
pub fn unsigned_vec_triple_gen_var_37() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_37,
        &random_primitive_int_vec_triple_gen_var_36,
        &special_random_unsigned_vec_triple_gen_var_37,
    )
}

// All triples of `Vec<Limb>` that meet the preconditions for `limbs_eq_mod`, where the `Natural`
// represented by the first `Vec` is not equal to the negative of `Natural` represented by the
// second `Vec` mod the `Natural` represented by the third `Vec`.
pub fn unsigned_vec_triple_gen_var_38() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_38,
        &random_primitive_int_vec_triple_gen_var_37,
        &special_random_unsigned_vec_triple_gen_var_38,
    )
}

// vars 39 through 41 are in malachite-base.

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_barrett_approx`.
pub fn unsigned_vec_triple_gen_var_42() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_42,
        &random_unsigned_vec_triple_gen_var_1,
        &special_random_unsigned_vec_triple_gen_var_42,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_barrett`.
pub fn unsigned_vec_triple_gen_var_43() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_43,
        &random_unsigned_vec_triple_gen_var_2,
        &special_random_unsigned_vec_triple_gen_var_43,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_to_out`.
pub fn unsigned_vec_triple_gen_var_44() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_44,
        &random_unsigned_vec_triple_gen_var_3,
        &special_random_unsigned_vec_triple_gen_var_44,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_to_out` and both the balanced and
// unbalanced div helper functions.
pub fn unsigned_vec_triple_gen_var_45() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_45,
        &random_unsigned_vec_triple_gen_var_4,
        &special_random_unsigned_vec_triple_gen_var_45,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_modular_div_barrett`.
pub fn unsigned_vec_triple_gen_var_46() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_46,
        &random_unsigned_vec_triple_gen_var_5,
        &special_random_unsigned_vec_triple_gen_var_46,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_modular_div`.
pub fn unsigned_vec_triple_gen_var_47() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_47,
        &random_unsigned_vec_triple_gen_var_6,
        &special_random_unsigned_vec_triple_gen_var_47,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_exact_to_out`.
pub fn unsigned_vec_triple_gen_var_48() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_48,
        &random_unsigned_vec_triple_gen_var_7,
        &special_random_unsigned_vec_triple_gen_var_48,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to both `limbs_div_to_out` and
// `limbs_div_exact_to_out`.
pub fn unsigned_vec_triple_gen_var_49() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_49,
        &random_unsigned_vec_triple_gen_var_8,
        &special_random_unsigned_vec_triple_gen_var_49,
    )
}

// vars 50 through 53 are in malachite-base.

// All triples of `Vec<Limb>` that are valid inputs to `limbs_eq_mod`, such that `limbs_eq_mod`
// would return `true`.
pub fn unsigned_vec_triple_gen_var_54() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_54,
        &random_unsigned_vec_triple_gen_var_11,
        &special_random_unsigned_vec_triple_gen_var_54,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_eq_mod`, such that `limbs_eq_mod`
// would return `false`.
pub fn unsigned_vec_triple_gen_var_55() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_55,
        &random_unsigned_vec_triple_gen_var_12,
        &special_random_unsigned_vec_triple_gen_var_55,
    )
}

// All triples of `Vec<Limb>` that are valid inputs to `limbs_div_mod_by_two_limb_normalized`.
pub fn unsigned_vec_triple_gen_var_56() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_56,
        &random_unsigned_vec_triple_gen_var_13,
        &special_random_unsigned_vec_triple_gen_var_56,
    )
}

// var 57 is in malachite-base.

// All `(Vec<T>, Vec<T>, Vec<T>)` that are valid inputs to both `limbs_mul_greater_to_out_toom_33`
// and `limbs_mul_greater_to_out_toom_33`.
pub fn unsigned_vec_triple_gen_var_58<T: PrimitiveUnsigned>() -> Generator<(Vec<T>, Vec<T>, Vec<T>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_triple_gen_var_58,
        &random_primitive_int_vec_triple_gen_var_45,
        &special_random_unsigned_vec_triple_gen_var_58,
    )
}

// var 59 is in malachite-base.

// -- (Vec<PrimitiveUnsigned> * 4) --

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_div_mod_to_out`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_1() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_1,
        &random_unsigned_vec_quadruple_gen_var_1,
        &special_random_unsigned_vec_quadruple_gen_var_1,
    )
}

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_modular_div_mod_barrett`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_2() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_2,
        &random_unsigned_vec_quadruple_gen_var_2,
        &special_random_unsigned_vec_quadruple_gen_var_2,
    )
}

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_modular_div_mod_barrett`, and the
// first, second and third `Vec`s would meet the preconditions of
// `limbs_modular_div_mod_divide_and_conquer`, given the correct `inverse`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_3() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_3,
        &random_unsigned_vec_quadruple_gen_var_3,
        &special_random_unsigned_vec_quadruple_gen_var_3,
    )
}

// All quadruples of `Vec<Limb>` that meet certain preconditions that enable comparing the
// performance of two kinds of Barrett division.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_4() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_4,
        &random_unsigned_vec_quadruple_gen_var_4,
        &special_random_unsigned_vec_quadruple_gen_var_4,
    )
}

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_div_mod_barrett`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_5() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_5,
        &random_unsigned_vec_quadruple_gen_var_5,
        &special_random_unsigned_vec_quadruple_gen_var_5,
    )
}

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_mod_pow`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_6() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_6,
        &random_unsigned_vec_quadruple_gen_var_6,
        &special_random_unsigned_vec_quadruple_gen_var_6,
    )
}

// All quadruples of `Vec<Limb>` that are valid inputs to `limbs_mod_pow_odd`.
#[allow(clippy::type_complexity)]
pub fn unsigned_vec_quadruple_gen_var_7() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>)>
{
    Generator::new(
        &exhaustive_unsigned_vec_quadruple_gen_var_7,
        &random_unsigned_vec_quadruple_gen_var_7,
        &special_random_unsigned_vec_quadruple_gen_var_7,
    )
}

// -- large types --

// vars 1 through 4 are in malachite-base

// All `(HalfGcdMatrix, Vec<Limb>, u8)` that are valid inputs to `HalfGcdMatrix::update_q`.
pub fn large_type_gen_var_5() -> Generator<(OwnedHalfGcdMatrix, Vec<Limb>, u8)> {
    Generator::new(
        &exhaustive_large_type_gen_var_5,
        &random_large_type_gen_var_5,
        &special_random_large_type_gen_var_5,
    )
}

// All `(HalfGcdMatrix1, Vec<Limb>, Vec<Limb>, Vec<Limb>)` that are valid inputs to
// `HalfGcdMatrix1::mul_vector`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_6() -> Generator<(HalfGcdMatrix1, Vec<Limb>, Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_large_type_gen_var_6,
        &random_large_type_gen_var_6,
        &special_random_large_type_gen_var_6,
    )
}

// All `(HalfGcdMatrix, HalfGcdMatrix1)` that are valid inputs to `HalfGcdMatrix::mul_matrix_1`.
pub fn large_type_gen_var_7() -> Generator<(OwnedHalfGcdMatrix, HalfGcdMatrix1)> {
    Generator::new(
        &exhaustive_large_type_gen_var_7,
        &random_large_type_gen_var_7,
        &special_random_large_type_gen_var_7,
    )
}

// All valid inputs to `limbs_matrix_mul_2_2`.
pub fn large_type_gen_var_8() -> Generator<T8> {
    Generator::new(
        &exhaustive_large_type_gen_var_8,
        &random_large_type_gen_var_8,
        &special_random_large_type_gen_var_8,
    )
}

// var 9 is in malachite-base.

#[cfg(feature = "32_bit_limbs")]
const PRIME_FACTORS_OF_LIMB_MAX: &[Limb] = &[3, 5, 17, 257, 65_537];
#[cfg(not(feature = "32_bit_limbs"))]
const PRIME_FACTORS_OF_LIMB_MAX: &[Limb] = &[3, 5, 17, 257, 641, 65_537, 6_700_417];

pub(crate) fn factors_of_limb_max() -> Vec<Limb> {
    lex_ordered_unique_vecs(PRIME_FACTORS_OF_LIMB_MAX.iter())
        .map(|pfs| pfs.into_iter().product())
        .collect()
}

// All `(Vec<Limb>, Vec<Limb>, Limb, Limb)` where the first `Vec` is at least as long as the second,
// and the first `Limb` is a divisor of `Limb::MAX`.
pub fn large_type_gen_var_10() -> Generator<(Vec<Limb>, Vec<Limb>, Limb, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_10,
        &random_large_type_gen_var_10,
        &special_random_large_type_gen_var_10,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_div_mod_schoolbook`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_11() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_11,
        &random_large_type_gen_var_11,
        &special_random_large_type_gen_var_11,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_div_mod_divide_and_conquer`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_12() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_12,
        &random_large_type_gen_var_12,
        &special_random_large_type_gen_var_12,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_modular_div_schoolbook`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_13() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_13,
        &random_large_type_gen_var_13,
        &special_random_large_type_gen_var_13,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_modular_div_mod_schoolbook`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_14() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_14,
        &random_large_type_gen_var_14,
        &special_random_large_type_gen_var_14,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_modular_div_mod_divide_and_conquer`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_15() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_15,
        &random_large_type_gen_var_15,
        &special_random_large_type_gen_var_15,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_modular_div_divide_and_conquer`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_16() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_16,
        &random_large_type_gen_var_16,
        &special_random_large_type_gen_var_16,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)` that are valid inputs to
// `limbs_modular_invert_small`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_17() -> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_17,
        &random_large_type_gen_var_17,
        &special_random_large_type_gen_var_17,
    )
}

// All `(Vec<Limb>, usize, Limb, Limb, u64)` that are valid inputs to
// `limbs_div_mod_extra_in_place`.
pub fn large_type_gen_var_18() -> Generator<(Vec<Limb>, usize, Limb, Limb, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_18,
        &random_large_type_gen_var_18,
        &special_random_large_type_gen_var_18,
    )
}

// All `(Vec<Limb>, usize, Vec<Limb>, Limb, Limb, u64)` that are valid inputs to
// `limbs_div_mod_extra`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_19() -> Generator<(Vec<Limb>, usize, Vec<Limb>, Limb, Limb, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_19,
        &random_large_type_gen_var_19,
        &special_random_large_type_gen_var_19,
    )
}

// All `(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>, usize, usize)` that are valid inputs to
// `limbs_div_barrett_large_product`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_20()
-> Generator<(Vec<Limb>, Vec<Limb>, Vec<Limb>, Vec<Limb>, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_20,
        &random_large_type_gen_var_20,
        &special_random_large_type_gen_var_20,
    )
}

#[allow(clippy::type_complexity)]
/// All nonuples of `Limb`s that are valid inputs to `limbs_mod_mul_two_limbs`.
pub fn large_type_gen_var_21() -> Generator<(Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb, Limb)>
{
    Generator::new(
        &exhaustive_large_type_gen_var_21,
        &random_large_type_gen_var_21,
        &special_random_large_type_gen_var_21,
    )
}

// var 22 is in malachite-base.

/// All `(u64, Vec<Natural>, FoerSequence<Natural>)` that are valid inputs to
/// `Rational::from_power_of_2_digits`.
pub fn large_type_gen_var_23() -> Generator<(u64, Vec<Natural>, FoerSequence<Natural>)> {
    Generator::new(
        &exhaustive_large_type_gen_var_23,
        &random_large_type_gen_var_23,
        &special_random_large_type_gen_var_23,
    )
}

/// All `(Vec<Natural>, FoerSequence<Natural>)` that are valid inputs to
/// `Rational::from_power_of_2_digits` with `log_base` == 1.
pub fn large_type_gen_var_24() -> Generator<(Vec<Natural>, FoerSequence<Natural>)> {
    Generator::new_no_special(
        &exhaustive_large_type_gen_var_24,
        &random_large_type_gen_var_24,
    )
}

/// All `(u64, Vec<Natural>, FoerSequence<Natural>)` that are valid inputs to
/// `Rational::from_digits`.
pub fn large_type_gen_var_25() -> Generator<(Natural, Vec<Natural>, FoerSequence<Natural>)> {
    Generator::new(
        &exhaustive_large_type_gen_var_25,
        &random_large_type_gen_var_25,
        &special_random_large_type_gen_var_24,
    )
}

/// All `(Vec<Natural>, FoerSequence<Natural>)` that are valid inputs to `Rational::from_digits`
/// with `base` == 10.
pub fn large_type_gen_var_26() -> Generator<(Vec<Natural>, FoerSequence<Natural>)> {
    Generator::new_no_special(
        &exhaustive_large_type_gen_var_26,
        &random_large_type_gen_var_26,
    )
}

// var 27 is in malachite-base.

// All valid `(r, f, e, b0, m, rnd)` inputs for `limbs_get_str_aux`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_28() -> Generator<(Vec<Limb>, u64, i64, i64, usize, RoundingMode)> {
    Generator::new(
        &exhaustive_large_type_gen_var_28,
        &random_large_type_gen_var_28,
        &special_random_large_type_gen_var_28,
    )
}

pub mod common;
pub mod exhaustive;
pub mod random;
pub mod special_random;

// -- (Natural, Natural, PrimitiveUnsigned, RoundingMode) --

// All `(Natural, Natural, u64, RoundingMode)` that are valid inputs to `Natural::mul_shr_round`.
pub fn natural_natural_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Natural, Natural, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// Valid inputs to `Natural::mul_shr_round` where `bits` is close to the width of the product, so
// that the short-product path is taken densely.
pub fn natural_natural_unsigned_rounding_mode_quadruple_gen_var_2()
-> Generator<(Natural, Natural, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_natural_natural_unsigned_rounding_mode_quadruple_gen_var_2,
        &random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_2,
        &special_random_natural_natural_unsigned_rounding_mode_quadruple_gen_var_2,
    )
}

// -- (Integer, Integer, PrimitiveUnsigned, RoundingMode) --

// All `(Integer, Integer, u64, RoundingMode)` that are valid inputs to `Integer::mul_shr_round`.
pub fn integer_integer_unsigned_rounding_mode_quadruple_gen_var_1()
-> Generator<(Integer, Integer, u64, RoundingMode)> {
    Generator::new(
        &exhaustive_integer_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &random_integer_integer_unsigned_rounding_mode_quadruple_gen_var_1,
        &special_random_integer_integer_unsigned_rounding_mode_quadruple_gen_var_1,
    )
}

// -- Schönhage–Strassen (the parts are in `common.rs`) --

// `(t, limbs)`: a residue.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_29() -> Generator<(Vec<Limb>, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_29,
        &random_large_type_gen_var_29,
        &special_random_large_type_gen_var_29,
    )
}

// `(a, limbs)`: a normalized residue.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_30() -> Generator<(Vec<Limb>, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_30,
        &random_large_type_gen_var_30,
        &special_random_large_type_gen_var_30,
    )
}

// `(t, limbs, d)`: a residue and a shift less than `Limb::WIDTH`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_31() -> Generator<(Vec<Limb>, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_31,
        &random_large_type_gen_var_31,
        &special_random_large_type_gen_var_31,
    )
}

// `(r, limbs, c)`: a residue and any limb.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_32() -> Generator<(Vec<Limb>, usize, Limb)> {
    Generator::new(
        &exhaustive_large_type_gen_var_32,
        &random_large_type_gen_var_32,
        &special_random_large_type_gen_var_32,
    )
}

// `(x, y)`: two slices of the same positive length.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_33() -> Generator<(Vec<Limb>, Vec<Limb>)> {
    Generator::new(
        &exhaustive_large_type_gen_var_33,
        &random_large_type_gen_var_33,
        &special_random_large_type_gen_var_33,
    )
}

// `(i1, i, limbs, w)`: a residue and the parameters of `fft_adjust`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_34() -> Generator<(Vec<Limb>, usize, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_34,
        &random_large_type_gen_var_34,
        &special_random_large_type_gen_var_34,
    )
}

// `(i1, i, limbs, w)`: a residue and the parameters of `fft_adjust_sqrt2`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_35() -> Generator<(Vec<Limb>, usize, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_35,
        &random_large_type_gen_var_35,
        &special_random_large_type_gen_var_35,
    )
}

// `(i1, i2, limbs, x, y)`: two residues and limb shifts less than `limbs`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_36() -> Generator<(Vec<Limb>, Vec<Limb>, usize, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_36,
        &random_large_type_gen_var_36,
        &special_random_large_type_gen_var_36,
    )
}

// `(i1, i2, i, limbs, w)`: two residues and the parameters of `fft_butterfly`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_37() -> Generator<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_37,
        &random_large_type_gen_var_37,
        &special_random_large_type_gen_var_37,
    )
}

// `(i1, i2, i, limbs, w)`: two residues and the parameters of `fft_butterfly_sqrt2`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_38() -> Generator<(Vec<Limb>, Vec<Limb>, usize, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_38,
        &random_large_type_gen_var_38,
        &special_random_large_type_gen_var_38,
    )
}

// `(s, t, limbs, b1, b2)`: two residues and shifts less than `2 * limbs * Limb::WIDTH`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_39() -> Generator<(Vec<Limb>, Vec<Limb>, usize, u64, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_39,
        &random_large_type_gen_var_39,
        &special_random_large_type_gen_var_39,
    )
}

// `(ii, n, w)`: `2 * n` residues, for `fft_radix2`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_40() -> Generator<(Vec<Vec<Limb>>, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_40,
        &random_large_type_gen_var_40,
        &special_random_large_type_gen_var_40,
    )
}

// `(ii, n, w, trunc)`: `2 * n` residues and an even `trunc` with `2 <= trunc <= 2 * n`, for
// `fft_truncate`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_41() -> Generator<(Vec<Vec<Limb>>, usize, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_41,
        &random_large_type_gen_var_41,
        &special_random_large_type_gen_var_41,
    )
}

// `(ii, n, w, trunc)`: `4 * n` residues and an even `trunc` with `2 * n < trunc <= 4 * n`, for
// `fft_truncate_sqrt2`. `w` is odd for some of the larger `n`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_42() -> Generator<(Vec<Vec<Limb>>, usize, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_42,
        &random_large_type_gen_var_42,
        &special_random_large_type_gen_var_42,
    )
}

// `(ii, n, w)`: `2 * n` residues, with `n >= 2`, for `fft_negacyclic`. `w` is odd for some of the
// larger `n`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_43() -> Generator<(Vec<Vec<Limb>>, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_43,
        &random_large_type_gen_var_43,
        &special_random_large_type_gen_var_43,
    )
}

// `(ii, n1, n2, w, c)`: a matrix of `n1 * n2` residues, the `w` of the whole transform, and a
// column `c < n1`, for `fft_radix2_twiddle` on that column.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_44() -> Generator<(Vec<Vec<Limb>>, usize, usize, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_44,
        &random_large_type_gen_var_44,
        &special_random_large_type_gen_var_44,
    )
}

// `(ii, n1, n2, w, c, trunc)`: as for `fft_radix2_twiddle`, and an even `trunc` with `2 <= trunc <=
// n2`, for `fft_truncate1_twiddle` on column `c`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_45() -> Generator<(Vec<Vec<Limb>>, usize, usize, u64, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_45,
        &random_large_type_gen_var_45,
        &special_random_large_type_gen_var_45,
    )
}

// `(ii, n, w, n1, trunc)`: `4 * n` residues and the parameters of `fft_mfa_truncate_sqrt2_outer`.
// `w` is odd for some of the larger `n`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_46() -> Generator<(Vec<Vec<Limb>>, usize, u64, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_46,
        &random_large_type_gen_var_46,
        &special_random_large_type_gen_var_46,
    )
}

// `(ii, jj, n, w, n1, trunc)`: `4 * n` residues, another `4 * n` residues unless squaring, and the
// parameters of `fft_mfa_truncate_sqrt2_inner`. `w` is odd for some of the larger `n`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_47() -> Generator<(
    Vec<Vec<Limb>>,
    Option<Vec<Vec<Limb>>>,
    usize,
    u64,
    usize,
    usize,
)> {
    Generator::new(
        &exhaustive_large_type_gen_var_47,
        &random_large_type_gen_var_47,
        &special_random_large_type_gen_var_47,
    )
}

// `(xs, ys, c, b)`: inputs to `flint_mpn_mulmod_2expp1_basecase`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_48() -> Generator<(Vec<Limb>, Option<Vec<Limb>>, Limb, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_48,
        &random_large_type_gen_var_48,
        &special_random_large_type_gen_var_48,
    )
}

// `(r, i2, n, w)`: normalized residues of `n * w / Limb::WIDTH` limbs, the second one absent when
// squaring, for `fft_mulmod_2expp1`. The number of limbs is small or one of the smallest that
// `fft_adjust_limbs` leaves unchanged above `FFT_MULMOD_2EXPP1_CUTOFF`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_49() -> Generator<(Vec<Limb>, Option<Vec<Limb>>, usize, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_49,
        &random_large_type_gen_var_49,
        &special_random_large_type_gen_var_49,
    )
}

// `(r1, i2, r_limbs, depth, w)`: residues with top limb zero, the second one absent when squaring,
// for `fft_mulmod_2expp1_negacyclic`, with the `depth` and `w` that `fft_mulmod_2expp1` would
// choose.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_50() -> Generator<(Vec<Limb>, Option<Vec<Limb>>, usize, u64, u64)> {
    Generator::new(
        &exhaustive_large_type_gen_var_50,
        &random_large_type_gen_var_50,
        &special_random_large_type_gen_var_50,
    )
}

// `(limbs, coeff_limbs, output_limbs)`: a nonempty slice to split into coefficients of
// `coeff_limbs` limbs, with `coeff_limbs <= output_limbs + 1`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_51() -> Generator<(Vec<Limb>, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_51,
        &random_large_type_gen_var_51,
        &special_random_large_type_gen_var_51,
    )
}

// `(limbs, bits, output_limbs)`: a nonempty slice to split into coefficients of `bits` bits, with
// `bits / Limb::WIDTH <= output_limbs`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_52() -> Generator<(Vec<Limb>, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_52,
        &random_large_type_gen_var_52,
        &special_random_large_type_gen_var_52,
    )
}

// `(res, poly, coeff_limbs, output_limbs)`: an accumulator and coefficients of `output_limbs + 1`
// limbs to add into it every `coeff_limbs` limbs.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_53() -> Generator<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_53,
        &random_large_type_gen_var_53,
        &special_random_large_type_gen_var_53,
    )
}

// `(res, poly, bits, output_limbs)`: an accumulator and coefficients of `output_limbs + 1` limbs to
// add into it every `bits` bits.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_54() -> Generator<(Vec<Limb>, Vec<Vec<Limb>>, u64, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_54,
        &random_large_type_gen_var_54,
        &special_random_large_type_gen_var_54,
    )
}

// `(ii, jj, depth, limbs, trunc)`: inputs to `fft_convolution` that take its truncated
// square-root-of-2 path (`depth <= 6`): `4 << depth` residues, and the same for `jj` unless
// squaring, whose product has length `trunc`.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_55()
-> Generator<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_55,
        &random_large_type_gen_var_55,
        &special_random_large_type_gen_var_55,
    )
}

// `(ii, jj, depth, limbs, trunc)`: inputs to `fft_convolution` that take its matrix Fourier path
// (`depth == 7`).
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_56()
-> Generator<(Vec<Vec<Limb>>, Option<Vec<Vec<Limb>>>, u64, usize, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_56,
        &random_large_type_gen_var_56,
        &special_random_large_type_gen_var_56,
    )
}

// `(xs, limbs)`: coefficients and a number of limbs that holds the absolute value of each.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_57() -> Generator<(Vec<Integer>, usize)> {
    Generator::new(
        &exhaustive_large_type_gen_var_57,
        &random_large_type_gen_var_57,
        &special_random_large_type_gen_var_57,
    )
}

// `(coeffs_f, limbs, sign)`: normalized residues to read coefficients from.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_58() -> Generator<(Vec<Vec<Limb>>, usize, bool)> {
    Generator::new(
        &exhaustive_large_type_gen_var_58,
        &random_large_type_gen_var_58,
        &special_random_large_type_gen_var_58,
    )
}

// `limbs`: numbers of limbs for `fft_adjust_limbs`, up to $2^{40}$.
#[allow(clippy::type_complexity)]
pub fn large_type_gen_var_59() -> Generator<usize> {
    Generator::new(
        &exhaustive_large_type_gen_var_59,
        &random_large_type_gen_var_59,
        &special_random_large_type_gen_var_59,
    )
}

// All `(NaturalVector, Vec<u64>)` where every `u64` in the `Vec` is less than the vector's
// dimension: a vector and a selection of its coordinates.
pub fn natural_vector_unsigned_vec_pair_gen_var_1() -> Generator<(NaturalVector, Vec<u64>)> {
    Generator::new_no_special(
        &exhaustive_natural_vector_unsigned_vec_pair_gen_var_1,
        &random_natural_vector_unsigned_vec_pair_gen_var_1,
    )
}

// All `(IntegerVector, Vec<u64>)` where every `u64` in the `Vec` is less than the vector's
// dimension: a vector and a selection of its coordinates.
pub fn integer_vector_unsigned_vec_pair_gen_var_1() -> Generator<(IntegerVector, Vec<u64>)> {
    Generator::new_no_special(
        &exhaustive_integer_vector_unsigned_vec_pair_gen_var_1,
        &random_integer_vector_unsigned_vec_pair_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is
// positive, the coefficients of all three polynomials are less than it, the third polynomial is
// nonzero with a leading coefficient coprime to the `Natural`, and the first two polynomials are
// shorter than the third.
pub fn natural_polynomial_triple_natural_quadruple_gen_var_1() -> Generator<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Generator::new(
        &exhaustive_natural_polynomial_triple_natural_quadruple_gen_var_1,
        &random_natural_polynomial_triple_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_triple_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of
// all three polynomials are less than 2 to the power of the `u64`, the third polynomial is nonzero
// with an odd leading coefficient, and the first two polynomials are shorter than the third.
pub fn natural_polynomial_triple_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_triple_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_triple_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_triple_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural` is
// positive, the coefficients of all three polynomials are less than it, the third polynomial is
// nonzero with a leading coefficient coprime to the `Natural`, and the second polynomial is shorter
// than the third.
pub fn natural_polynomial_triple_natural_quadruple_gen_var_2() -> Generator<(
    NaturalPolynomial,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Generator::new(
        &exhaustive_natural_polynomial_triple_natural_quadruple_gen_var_2,
        &random_natural_polynomial_triple_natural_quadruple_gen_var_2,
        &special_random_natural_polynomial_triple_natural_quadruple_gen_var_2,
    )
}

// All `(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients of
// all three polynomials are less than 2 to the power of the `u64`, the third polynomial is nonzero
// with an odd leading coefficient, and the second polynomial is shorter than the third.
pub fn natural_polynomial_triple_unsigned_quadruple_gen_var_2()
-> Generator<(NaturalPolynomial, NaturalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_triple_unsigned_quadruple_gen_var_2,
        &random_natural_polynomial_triple_unsigned_quadruple_gen_var_2,
        &special_random_natural_polynomial_triple_unsigned_quadruple_gen_var_2,
    )
}

// All `(NaturalPolynomial, u64, NaturalPolynomial, Natural)` where the `Natural` is positive, the
// coefficients of both polynomials are less than it, the second polynomial is nonzero with a
// leading coefficient coprime to it, and the first polynomial is shorter than the second.
pub fn natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, u64, NaturalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1,
        &random_natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_unsigned_natural_polynomial_natural_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, NaturalPolynomial, u64)` where the coefficients of both polynomials
// are less than 2 to the power of the last `u64`, the second polynomial is nonzero with an odd
// leading coefficient, and the first polynomial is shorter than the second.
pub fn natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1()
-> Generator<(NaturalPolynomial, u64, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_unsigned_natural_polynomial_unsigned_quadruple_gen_var_1,
    )
}

// All `(NaturalPolynomial, u64, Natural)` where the polynomial's coefficients are less than the
// `Natural`, its constant coefficient is 0, its coefficient of $x$ is coprime to the `Natural`, and
// the `u64` is small.
pub fn natural_polynomial_unsigned_natural_triple_gen_var_5()
-> Generator<(NaturalPolynomial, u64, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_natural_triple_gen_var_5,
        &random_natural_polynomial_unsigned_natural_triple_gen_var_5,
        &special_random_natural_polynomial_unsigned_natural_triple_gen_var_5,
    )
}

// All `(NaturalPolynomial, u64, u64)` where the polynomial's coefficients are less than 2 to the
// power of the last `u64`, its constant coefficient is 0, its coefficient of $x$ is odd, and the
// first `u64` is small.
pub fn natural_polynomial_unsigned_unsigned_triple_gen_var_7()
-> Generator<(NaturalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_unsigned_unsigned_triple_gen_var_7,
        &random_natural_polynomial_unsigned_unsigned_triple_gen_var_7,
        &special_random_natural_polynomial_unsigned_unsigned_triple_gen_var_7,
    )
}

// All `(IntegerPolynomial, u64)` where the polynomial's constant coefficient is 0, its coefficient
// of $x$ is 1 or -1, and the `u64` is at most 19.
pub fn integer_polynomial_unsigned_pair_gen_var_8() -> Generator<(IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_integer_polynomial_unsigned_pair_gen_var_8,
        &random_integer_polynomial_unsigned_pair_gen_var_8,
        &special_random_integer_polynomial_unsigned_pair_gen_var_8,
    )
}

// -- (NaturalPolynomial, NaturalMatrix, Natural) --

// All `(NaturalPolynomial, NaturalMatrix, Natural)` where the matrix is square and the coefficients
// of the polynomial and the elements of the matrix are less than the `Natural`.
pub fn natural_polynomial_natural_matrix_natural_triple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalMatrix, Natural)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_matrix_natural_triple_gen_var_1,
        &random_natural_polynomial_natural_matrix_natural_triple_gen_var_1,
        &special_random_natural_polynomial_natural_matrix_natural_triple_gen_var_1,
    )
}

// -- (NaturalPolynomial, NaturalMatrix, u64) --

// All `(NaturalPolynomial, NaturalMatrix, u64)` where the matrix is square and the coefficients of
// the polynomial and the elements of the matrix are less than 2 to the power of the `u64`.
pub fn natural_polynomial_natural_matrix_unsigned_triple_gen_var_1()
-> Generator<(NaturalPolynomial, NaturalMatrix, u64)> {
    Generator::new(
        &exhaustive_natural_polynomial_natural_matrix_unsigned_triple_gen_var_1,
        &random_natural_polynomial_natural_matrix_unsigned_triple_gen_var_1,
        &special_random_natural_polynomial_natural_matrix_unsigned_triple_gen_var_1,
    )
}

// -- (IntegerPolynomial, IntegerMatrix) --

// All `(IntegerPolynomial, IntegerMatrix)` where the matrix is square, with small coefficients and
// elements in the random modes.
pub fn integer_polynomial_integer_matrix_pair_gen_var_1()
-> Generator<(IntegerPolynomial, IntegerMatrix)> {
    Generator::new(
        &exhaustive_integer_polynomial_integer_matrix_pair_gen_var_1,
        &random_integer_polynomial_integer_matrix_pair_gen_var_1,
        &special_random_integer_polynomial_integer_matrix_pair_gen_var_1,
    )
}

// -- (Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, Natural) --

// All `(Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, Natural)` where the `Natural`
// is positive, the coefficients of all the polynomials are less than it, the last polynomial is
// nonzero with a leading coefficient coprime to the `Natural`, and the second-to-last polynomial is
// shorter than the last.
pub fn natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1() -> Generator<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    Natural,
)> {
    Generator::new(
        &exhaustive_natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1,
        &random_natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1,
        &special_random_natural_polynomial_vec_natural_polynomial_pair_natural_quadruple_gen_var_1,
    )
}

// -- (Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, u64) --

// All `(Vec<NaturalPolynomial>, NaturalPolynomial, NaturalPolynomial, u64)` where the coefficients
// of all the polynomials are less than 2 to the power of the `u64`, the last polynomial is nonzero
// with an odd leading coefficient, and the second-to-last polynomial is shorter than the last.
pub fn natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1() -> Generator<(
    Vec<NaturalPolynomial>,
    NaturalPolynomial,
    NaturalPolynomial,
    u64,
)> {
    Generator::new(
        &exhaustive_natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1,
        &random_natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1,
        &special_random_natural_polynomial_vec_natural_polynomial_pair_unsigned_quadruple_gen_var_1,
    )
}

// -- (EcppCertificate, Natural) --

// Elliptic curve primality certificates paired with the Natural they are claimed to prove prime:
// fixture certificates, unchanged or corrupted.
pub fn ecpp_certificate_natural_pair_gen() -> Generator<(
    crate::natural::factorization::ecpp::EcppCertificate,
    Natural,
)> {
    Generator::new(
        &exhaustive_ecpp_certificate_natural_pair_gen,
        &random_ecpp_certificate_natural_pair_gen,
        &special_random_ecpp_certificate_natural_pair_gen,
    )
}

// -- ecpp cornacchia --

// Inputs (n, d, sqrt_d) for Cornacchia's algorithm: odd n, mostly prime, a negative discriminant d
// coprime to n, and usually a square root of d modulo n.
pub fn ecpp_cornacchia_gen() -> Generator<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Generator::new(
        &exhaustive_ecpp_cornacchia_gen,
        &random_ecpp_cornacchia_gen,
        &special_random_ecpp_cornacchia_gen,
    )
}

// -- ecpp disc_table --

// Inputs (k, dmax, hmax, omax, costmax) for the ECPP discriminant table on the first k odd primes.
pub fn ecpp_disc_table_gen() -> Generator<(usize, i64, i64, i64, f64)> {
    Generator::new(
        &exhaustive_ecpp_disc_table_gen,
        &random_ecpp_disc_table_gen,
        &special_random_ecpp_disc_table_gen,
    )
}

// -- ecpp disc_cost --

// Inputs (d, veven, nmodp, bits) for the ECPP discriminant cost estimate: a discriminant of a pool,
// the parity of v, optional residues of n modulo 5, 7, 11, and 13, and a bit size.
pub fn ecpp_disc_cost_gen() -> Generator<(
    crate::natural::factorization::ecpp::disc::EcppDisc,
    bool,
    Option<[u64; 4]>,
    i64,
)> {
    Generator::new(
        &exhaustive_ecpp_disc_cost_gen,
        &random_ecpp_disc_cost_gen,
        &special_random_ecpp_disc_cost_gen,
    )
}

// -- ecpp_cm_point --

// Inputs (a, b, d, p) for eta and j at the CM point (-b + sqrt(d)) / (2a) of a positive definite
// form (a, b, c), reduced or not, of discriminant d = b^2 - 4ac, at precision p.
pub fn ecpp_cm_point_gen() -> Generator<(i64, i64, i64, u64)> {
    Generator::new(
        &exhaustive_ecpp_cm_point_gen,
        &random_ecpp_cm_point_gen,
        &special_random_ecpp_cm_point_gen,
    )
}

// -- ecpp_weber_value --

// Inputs (a, b, d, p) for the Weber value: primitive forms of discriminants d with 4 | d and 4 not
// dividing d / 4, at precision p.
pub fn ecpp_weber_value_gen() -> Generator<(i64, i64, i64, u64)> {
    Generator::new(
        &exhaustive_ecpp_weber_value_gen,
        &random_ecpp_weber_value_gen,
        &special_random_ecpp_weber_value_gen,
    )
}

// -- ecpp_complex_exp --

// Inputs (z, p) for the fixed-point complex exponential: z at precision p, with |Re z| < 2^10 and
// |Im z| < 2^11.
pub fn ecpp_complex_exp_gen() -> Generator<(crate::gaussian_integer::GaussianInteger, u64)> {
    Generator::new(
        &exhaustive_ecpp_complex_exp_gen,
        &random_ecpp_complex_exp_gen,
        &special_random_ecpp_complex_exp_gen,
    )
}

// -- ecpp_fixed_pi --

// Precisions for fixed-point pi.
pub fn ecpp_fixed_pi_gen() -> Generator<u64> {
    Generator::new(
        &exhaustive_ecpp_fixed_pi_gen,
        &random_ecpp_fixed_pi_gen,
        &special_random_ecpp_fixed_pi_gen,
    )
}

// -- ecpp_hilbert_class_poly --

// Discriminants d <= 0, valid or not, for the Hilbert class polynomial: |d| up to 20000 (random) or
// 50000 (special random).
pub fn ecpp_hilbert_class_poly_gen() -> Generator<i64> {
    Generator::new(
        &exhaustive_ecpp_hilbert_class_poly_gen,
        &random_ecpp_hilbert_class_poly_gen,
        &special_random_ecpp_hilbert_class_poly_gen,
    )
}

// -- ecpp_class_poly_genus --

// Inputs (d, pstar, sqrts, n) for the genus factor of the Hilbert class polynomial: a discriminant
// with at least 2 genus characters, its p_i^* (and q0), a prime n with all genus characters 1, and
// square roots of the p_i^* modulo n.
pub fn ecpp_class_poly_genus_gen() -> Generator<(
    i64,
    alloc::vec::Vec<i64>,
    alloc::vec::Vec<crate::natural::Natural>,
    crate::natural::Natural,
)> {
    Generator::new(
        &exhaustive_ecpp_class_poly_genus_gen,
        &random_ecpp_class_poly_genus_gen,
        &special_random_ecpp_class_poly_genus_gen,
    )
}

// -- ecpp_form_discriminant --

// Negative discriminants, valid (0 or 1 mod 4) or not, for binary quadratic forms: |d| up to 20000
// (random) or 2^20 (special random).
pub fn ecpp_form_discriminant_gen() -> Generator<i64> {
    Generator::new(
        &exhaustive_ecpp_form_discriminant_gen,
        &random_ecpp_form_discriminant_gen,
        &special_random_ecpp_form_discriminant_gen,
    )
}

// -- ecpp_form_compose --

// Inputs (d, f1, f2) for the composition of binary quadratic forms: two reduced forms of a
// discriminant d.
pub fn ecpp_form_compose_gen() -> Generator<(i64, (i64, i64, i64), (i64, i64, i64))> {
    Generator::new(
        &exhaustive_ecpp_form_compose_gen,
        &random_ecpp_form_compose_gen,
        &special_random_ecpp_form_compose_gen,
    )
}

// -- ecpp_form_pow --

// Inputs (d, f, e) for powers of binary quadratic forms: a reduced form of a discriminant d and an
// exponent (special random: any u64).
pub fn ecpp_form_pow_gen() -> Generator<(i64, (i64, i64, i64), u64)> {
    Generator::new(
        &exhaustive_ecpp_form_pow_gen,
        &random_ecpp_form_pow_gen,
        &special_random_ecpp_form_pow_gen,
    )
}

// -- ecpp_tower_numerics --

// Inputs (d, kummer, force_j) for the class field tower numerics: discriminants, valid or not, with
// the flags of `tower_numerics` (special random: discriminants whose tower can carry Kummer data).
pub fn ecpp_tower_numerics_gen() -> Generator<(i64, bool, bool)> {
    Generator::new(
        &exhaustive_ecpp_tower_numerics_gen,
        &random_ecpp_tower_numerics_gen,
        &special_random_ecpp_tower_numerics_gen,
    )
}

// -- ecpp cbrt_mod --

// Inputs (z, n, seed) for `cbrt_mod`, cube roots modulo a prime.
pub fn ecpp_cbrt_mod_gen() -> Generator<(crate::natural::Natural, crate::natural::Natural, u64)> {
    Generator::new(
        &exhaustive_ecpp_cbrt_mod_gen,
        &random_ecpp_cbrt_mod_gen,
        &special_random_ecpp_cbrt_mod_gen,
    )
}

// -- ecpp root_radicals --

// Inputs (f, n, seed) for `root_radicals`: monic polynomials of degree up to 5 modulo a prime.
pub fn ecpp_root_radicals_gen() -> Generator<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_root_radicals_gen,
        &random_ecpp_root_radicals_gen,
        &special_random_ecpp_root_radicals_gen,
    )
}

// -- ecpp poly_root --

// Inputs (f, n, seed) for `poly_root`: split monic polynomials modulo a prime.
pub fn ecpp_poly_root_gen() -> Generator<(
    crate::natural_polynomial::NaturalPolynomial,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_poly_root_gen,
        &random_ecpp_poly_root_gen,
        &special_random_ecpp_poly_root_gen,
    )
}

// -- ecpp root_mod_p --

// Inputs (z, p, n, seed) for `root_mod_p`, p-th roots modulo a prime.
pub fn ecpp_root_mod_p_gen()
-> Generator<(crate::natural::Natural, u64, crate::natural::Natural, u64)> {
    Generator::new(
        &exhaustive_ecpp_root_mod_p_gen,
        &random_ecpp_root_mod_p_gen,
        &special_random_ecpp_root_mod_p_gen,
    )
}

// -- ecpp weber_to_j --

// Inputs (g, d, n) for `weber_to_j`.
pub fn ecpp_weber_to_j_gen() -> Generator<(crate::natural::Natural, i64, crate::natural::Natural)> {
    Generator::new(
        &exhaustive_ecpp_weber_to_j_gen,
        &random_ecpp_weber_to_j_gen,
        &special_random_ecpp_weber_to_j_gen,
    )
}

// -- ecpp class_poly_tower --

// Inputs (d, n, kummer, force_j, seed) for `class_poly_tower_with_flags`, with n a prime for which
// H_D splits completely.
pub fn ecpp_class_poly_tower_gen() -> Generator<(i64, crate::natural::Natural, bool, bool, u64)> {
    Generator::new(
        &exhaustive_ecpp_class_poly_tower_gen,
        &random_ecpp_class_poly_tower_gen,
        &special_random_ecpp_class_poly_tower_gen,
    )
}

// -- ecpp curve_from_j --

// Inputs (j, n) for `curve_from_j`, with n prime.
pub fn ecpp_curve_from_j_gen() -> Generator<(crate::natural::Natural, crate::natural::Natural)> {
    Generator::new(
        &exhaustive_ecpp_curve_from_j_gen,
        &random_ecpp_curve_from_j_gen,
        &special_random_ecpp_curve_from_j_gen,
    )
}

// -- ecpp random_point --

// Inputs (a, b, n, seed) for `random_point`, with n an odd prime.
pub fn ecpp_random_point_gen() -> Generator<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_random_point_gen,
        &random_ecpp_random_point_gen,
        &special_random_ecpp_random_point_gen,
    )
}

// -- ecpp find_point --

// Inputs (a, b, q, k, n, seed) for `find_point`: the curves of a candidate, with n prime.
pub fn ecpp_find_point_gen() -> Generator<(
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_find_point_gen,
        &random_ecpp_find_point_gen,
        &special_random_ecpp_find_point_gen,
    )
}

// -- ecpp class_poly_root --

// Inputs (c, n, seed) for `class_poly_root`: candidates for primes n.
pub fn ecpp_class_poly_root_gen() -> Generator<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_class_poly_root_gen,
        &random_ecpp_class_poly_root_gen,
        &special_random_ecpp_class_poly_root_gen,
    )
}

// -- ecpp realise --

// Inputs (c, n, seed) for `realise`: candidates for primes n that can make a valid step.
pub fn ecpp_realise_gen() -> Generator<(
    crate::natural::factorization::ecpp::candidate::EcppCandidate,
    crate::natural::Natural,
    u64,
)> {
    Generator::new(
        &exhaustive_ecpp_realise_gen,
        &random_ecpp_realise_gen,
        &special_random_ecpp_realise_gen,
    )
}

// -- ecpp tune --

// Inputs (bits) for `ecpp_tune`.
pub fn ecpp_tune_gen() -> Generator<i64> {
    Generator::new(
        &exhaustive_ecpp_tune_gen,
        &random_ecpp_tune_gen,
        &special_random_ecpp_tune_gen,
    )
}

// -- ecpp sqrt_mod_shared --

// Inputs (a, n) for `sqrt_mod_shared`, with n an odd prime.
pub fn ecpp_sqrt_mod_shared_gen() -> Generator<(crate::natural::Natural, crate::natural::Natural)> {
    Generator::new(
        &exhaustive_ecpp_sqrt_mod_shared_gen,
        &random_ecpp_sqrt_mod_shared_gen,
        &special_random_ecpp_sqrt_mod_shared_gen,
    )
}

// -- ecpp remainder_tree --

// Inputs (x, ms) for `remainder_tree`, with nonzero moduli.
pub fn ecpp_remainder_tree_gen() -> Generator<(
    crate::natural::Natural,
    alloc::vec::Vec<crate::natural::Natural>,
)> {
    Generator::new(
        &exhaustive_ecpp_remainder_tree_gen,
        &random_ecpp_remainder_tree_gen,
        &special_random_ecpp_remainder_tree_gen,
    )
}

// -- ecpp prove --

// Inputs n for `EcppCertificate::prove`: probable primes above 2^64 and composites, some of them
// with no small factor, and small numbers.
pub fn ecpp_prove_gen() -> Generator<crate::natural::Natural> {
    Generator::new(
        &exhaustive_ecpp_prove_gen,
        &random_ecpp_prove_gen,
        &special_random_ecpp_prove_gen,
    )
}

// -- ecpp scan --

// Inputs (n, k) for the discriminant search: a probable prime n above 2^64 and a number of
// candidates.
pub fn ecpp_scan_gen() -> Generator<(crate::natural::Natural, usize)> {
    Generator::new(
        &exhaustive_ecpp_scan_gen,
        &random_ecpp_scan_gen,
        &special_random_ecpp_scan_gen,
    )
}

// -- EcppStep --

// Steps of elliptic curve primality certificates: steps of fixture certificates, unchanged or
// corrupted.
pub fn ecpp_step_gen() -> Generator<crate::natural::factorization::ecpp::EcppStep> {
    Generator::new(
        &exhaustive_ecpp_step_gen,
        &random_ecpp_step_gen,
        &special_random_ecpp_step_gen,
    )
}

// -- String --

// Elliptic curve primality certificates as text, in either format: fixture certificates, unchanged
// or corrupted.
pub fn ecpp_string_gen() -> Generator<alloc::string::String> {
    Generator::new_no_special(&exhaustive_ecpp_string_gen, &random_ecpp_string_gen)
}

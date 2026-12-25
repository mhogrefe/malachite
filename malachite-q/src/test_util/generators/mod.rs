// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use crate::rational_matrix::RationalMatrix;
use crate::rational_polynomial::RationalPolynomial;
use crate::rational_vector::RationalVector;
use crate::test_util::generators::common::{
    rational_integer_pair_rm, rational_natural_pair_rm, rational_nrm, rational_pair_1_nrm,
    rational_pair_1_rm, rational_pair_nm, rational_pair_nrm, rational_pair_rm, rational_rm,
    rational_vec_nrm,
};
use crate::test_util::generators::exhaustive::*;
use crate::test_util::generators::random::*;
use crate::test_util::generators::special_random::*;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::string::options::ToSciOptions;
use malachite_base::num::conversion::traits::{ConvertibleFrom, ExactFrom};
use malachite_base::rounding_modes::RoundingMode;
use malachite_base::test_util::generators::common::Generator;
use malachite_base::unsigned_matrix::UnsignedMatrix;
use malachite_base::unsigned_polynomial::UnsignedPolynomial;
use malachite_base::unsigned_vector::UnsignedVector;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::integer_vector::IntegerVector;
use malachite_nz::natural::Natural;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::natural_vector::NaturalVector;
use num::BigRational;
use std::ops::Shr;

// -- Natural --

// (a, m) with a < m and m > 2: valid inputs of Rational::reconstruct
pub fn natural_pair_gen_var_1() -> Generator<(Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_pair_gen_var_1,
        &random_natural_pair_gen_var_1,
        &special_random_natural_pair_gen_var_1,
    )
}

// (a, m, n_bound, d_bound) with a < m and positive bounds: valid inputs of
// Rational::reconstruct_with_bounds
pub fn natural_quadruple_gen_var_1() -> Generator<(Natural, Natural, Natural, Natural)> {
    Generator::new(
        &exhaustive_natural_quadruple_gen_var_1,
        &random_natural_quadruple_gen_var_1,
        &special_random_natural_quadruple_gen_var_1,
    )
}

// -- GaussianRational --

pub fn gaussian_rational_gen() -> Generator<GaussianRational> {
    Generator::new(
        &exhaustive_gaussian_rational_gen,
        &random_gaussian_rational_gen,
        &special_random_gaussian_rational_gen,
    )
}

// All purely real `GaussianRational`s.
pub fn gaussian_rational_gen_var_1() -> Generator<GaussianRational> {
    Generator::new(
        &exhaustive_gaussian_rational_gen_var_1,
        &random_gaussian_rational_gen_var_1,
        &special_random_gaussian_rational_gen_var_1,
    )
}

// All purely imaginary `GaussianRational`s.
pub fn gaussian_rational_gen_var_2() -> Generator<GaussianRational> {
    Generator::new(
        &exhaustive_gaussian_rational_gen_var_2,
        &random_gaussian_rational_gen_var_2,
        &special_random_gaussian_rational_gen_var_2,
    )
}

// All nonzero `GaussianRational`s.
pub fn gaussian_rational_gen_var_3() -> Generator<GaussianRational> {
    Generator::new(
        &exhaustive_gaussian_rational_gen_var_3,
        &random_gaussian_rational_gen_var_3,
        &special_random_gaussian_rational_gen_var_3,
    )
}

// All `GaussianRational`s that are perfect squares.
pub fn gaussian_rational_gen_var_4() -> Generator<GaussianRational> {
    Generator::new(
        &exhaustive_gaussian_rational_gen_var_4,
        &random_gaussian_rational_gen_var_4,
        &special_random_gaussian_rational_gen_var_4,
    )
}

pub fn gaussian_rational_pair_gen() -> Generator<(GaussianRational, GaussianRational)> {
    Generator::new(
        &exhaustive_gaussian_rational_pair_gen,
        &random_gaussian_rational_pair_gen,
        &special_random_gaussian_rational_pair_gen,
    )
}

// All pairs of `GaussianRational`s where the second `GaussianRational` is nonzero.
pub fn gaussian_rational_pair_gen_var_1() -> Generator<(GaussianRational, GaussianRational)> {
    Generator::new(
        &exhaustive_gaussian_rational_pair_gen_var_1,
        &random_gaussian_rational_pair_gen_var_1,
        &special_random_gaussian_rational_pair_gen_var_1,
    )
}

pub fn gaussian_rational_triple_gen()
-> Generator<(GaussianRational, GaussianRational, GaussianRational)> {
    Generator::new(
        &exhaustive_gaussian_rational_triple_gen,
        &random_gaussian_rational_triple_gen,
        &special_random_gaussian_rational_triple_gen,
    )
}

pub fn gaussian_rational_quadruple_gen() -> Generator<(
    GaussianRational,
    GaussianRational,
    GaussianRational,
    GaussianRational,
)> {
    Generator::new(
        &exhaustive_gaussian_rational_quadruple_gen,
        &random_gaussian_rational_quadruple_gen,
        &special_random_gaussian_rational_quadruple_gen,
    )
}

// -- (GaussianRational, GaussianInteger) --

pub fn gaussian_rational_gaussian_integer_pair_gen()
-> Generator<(GaussianRational, GaussianInteger)> {
    Generator::new(
        &exhaustive_gaussian_rational_gaussian_integer_pair_gen,
        &random_gaussian_rational_gaussian_integer_pair_gen,
        &special_random_gaussian_rational_gaussian_integer_pair_gen,
    )
}

// -- (GaussianRational, Integer) --

pub fn gaussian_rational_integer_pair_gen() -> Generator<(GaussianRational, Integer)> {
    Generator::new(
        &exhaustive_gaussian_rational_integer_pair_gen,
        &random_gaussian_rational_integer_pair_gen,
        &special_random_gaussian_rational_integer_pair_gen,
    )
}

// -- (GaussianRational, Natural) --

pub fn gaussian_rational_natural_pair_gen() -> Generator<(GaussianRational, Natural)> {
    Generator::new(
        &exhaustive_gaussian_rational_natural_pair_gen,
        &random_gaussian_rational_natural_pair_gen,
        &special_random_gaussian_rational_natural_pair_gen,
    )
}

// -- (GaussianRational, PrimitiveFloat) --

pub fn gaussian_rational_primitive_float_pair_gen<T: PrimitiveFloat>()
-> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_primitive_float_pair_gen,
        &random_gaussian_rational_primitive_float_pair_gen,
        &special_random_gaussian_rational_primitive_float_pair_gen,
    )
}

// -- (GaussianRational, PrimitiveSigned) --

pub fn gaussian_rational_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_signed_pair_gen,
        &random_gaussian_rational_primitive_int_pair_gen,
        &special_random_gaussian_rational_signed_pair_gen,
    )
}

// -- (GaussianRational, PrimitiveUnsigned) --

pub fn gaussian_rational_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pair_gen,
        &random_gaussian_rational_primitive_int_pair_gen,
        &special_random_gaussian_rational_unsigned_pair_gen,
    )
}

// All `(GaussianRational, T)` where `T` is small and signed.
pub fn gaussian_rational_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_signed_pair_gen_var_1,
        &random_gaussian_rational_signed_pair_gen_var_1,
        &special_random_gaussian_rational_signed_pair_gen_var_1,
    )
}

// All `(GaussianRational, T)` where `T` is small and unsigned.
pub fn gaussian_rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pair_gen_var_1,
        &random_gaussian_rational_unsigned_pair_gen_var_1,
        &special_random_gaussian_rational_unsigned_pair_gen_var_1,
    )
}

// All `(GaussianRational, T)` where `T` is unsigned, small, and positive.
pub fn gaussian_rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(GaussianRational, T)> {
    Generator::new(
        &exhaustive_gaussian_rational_unsigned_pair_gen_var_2,
        &random_gaussian_rational_unsigned_pair_gen_var_2,
        &special_random_gaussian_rational_unsigned_pair_gen_var_2,
    )
}

// -- (GaussianRational, Rational) --

pub fn gaussian_rational_rational_pair_gen() -> Generator<(GaussianRational, Rational)> {
    Generator::new(
        &exhaustive_gaussian_rational_rational_pair_gen,
        &random_gaussian_rational_rational_pair_gen,
        &special_random_gaussian_rational_rational_pair_gen,
    )
}

// -- Rational --

pub fn rational_gen() -> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen,
        &random_rational_gen,
        &special_random_rational_gen,
    )
}

pub fn rational_gen_rm() -> Generator<(rug::Rational, Rational)> {
    Generator::new(
        &|| rational_rm(exhaustive_rational_gen()),
        &|config| rational_rm(random_rational_gen(config)),
        &|config| rational_rm(special_random_rational_gen(config)),
    )
}

pub fn rational_gen_nrm() -> Generator<(BigRational, rug::Rational, Rational)> {
    Generator::new(
        &|| rational_nrm(exhaustive_rational_gen()),
        &|config| rational_nrm(random_rational_gen(config)),
        &|config| rational_nrm(special_random_rational_gen(config)),
    )
}

// All nonzero `Rational`s.
pub fn rational_gen_var_1() -> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen_var_1,
        &random_rational_gen_var_1,
        &special_random_rational_gen_var_1,
    )
}

pub fn rational_gen_var_1_nrm() -> Generator<(BigRational, rug::Rational, Rational)> {
    Generator::new(
        &|| rational_nrm(exhaustive_rational_gen_var_1()),
        &|config| rational_nrm(random_rational_gen_var_1(config)),
        &|config| rational_nrm(special_random_rational_gen_var_1(config)),
    )
}

// All positive `Rational`s.
pub fn rational_gen_var_2() -> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen_var_2,
        &random_rational_gen_var_2,
        &special_random_rational_gen_var_2,
    )
}

// All non-negative `Rational`s.
pub fn rational_gen_var_3() -> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen_var_3,
        &random_rational_gen_var_3,
        &special_random_rational_gen_var_3,
    )
}

// All `Rational`s that are equal to a primitive float of type `T`.
pub fn rational_gen_var_4<T: PrimitiveFloat>() -> Generator<Rational>
where
    Rational: TryFrom<T>,
{
    Generator::new(
        &exhaustive_rational_gen_var_4::<T>,
        &random_rational_gen_var_4::<T>,
        &special_random_rational_gen_var_4::<T>,
    )
}

// All `Rational`s that are not equal to any primitive float of type `T`.
pub fn rational_gen_var_5<T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat>()
-> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen_var_5::<T>,
        &random_rational_gen_var_5::<T>,
        &special_random_rational_gen_var_5::<T>,
    )
}

// All `Rational`s that are halfway between two adjacent floats of type `T`.
pub fn rational_gen_var_6<T: PrimitiveFloat>() -> Generator<Rational>
where
    Rational: TryFrom<T>,
{
    Generator::new(
        &exhaustive_rational_gen_var_6::<T>,
        &random_rational_gen_var_6::<T>,
        &special_random_rational_gen_var_6::<T>,
    )
}

// All `Rational`s with small numerator and denominator.
pub fn rational_gen_var_7() -> Generator<Rational> {
    Generator::new_no_special(&exhaustive_rational_gen, &random_rational_gen_var_7)
}

// All positive `Rational`s that are not equal to 1.
pub fn rational_gen_var_8() -> Generator<Rational> {
    Generator::new(
        &exhaustive_rational_gen_var_7,
        &random_rational_gen_var_8,
        &special_random_rational_gen_var_7,
    )
}

// -- (Rational, Integer) --

pub fn rational_integer_pair_gen() -> Generator<(Rational, Integer)> {
    Generator::new(
        &exhaustive_rational_integer_pair_gen,
        &random_rational_integer_pair_gen,
        &special_random_rational_integer_pair_gen,
    )
}

pub fn rational_integer_pair_gen_rm()
-> Generator<((rug::Rational, rug::Integer), (Rational, Integer))> {
    Generator::new(
        &|| rational_integer_pair_rm(exhaustive_rational_integer_pair_gen()),
        &|config| rational_integer_pair_rm(random_rational_integer_pair_gen(config)),
        &|config| rational_integer_pair_rm(random_rational_integer_pair_gen(config)),
    )
}

// -- (Rational, Integer, Integer) --

pub fn rational_integer_integer_triple_gen() -> Generator<(Rational, Integer, Integer)> {
    Generator::new(
        &exhaustive_rational_integer_integer_triple_gen,
        &random_rational_integer_integer_triple_gen,
        &special_random_rational_integer_integer_triple_gen,
    )
}

// -- (Rational, Natural) --

pub fn rational_natural_pair_gen() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen,
        &random_rational_natural_pair_gen,
        &special_random_rational_natural_pair_gen,
    )
}

pub fn rational_natural_pair_gen_rm()
-> Generator<((rug::Rational, rug::Integer), (Rational, Natural))> {
    Generator::new(
        &|| rational_natural_pair_rm(exhaustive_rational_natural_pair_gen()),
        &|config| rational_natural_pair_rm(random_rational_natural_pair_gen(config)),
        &|config| rational_natural_pair_rm(random_rational_natural_pair_gen(config)),
    )
}

// All `(Rational, Natural)` where the `Natural` is greater than 1.
pub fn rational_natural_pair_gen_var_1() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen_var_1,
        &random_rational_natural_pair_gen_var_1,
        &special_random_rational_natural_pair_gen_var_1,
    )
}

// All `(Rational, Natural)` where the `Rational` has a small numerator and denominator, and the
// `Natural` is greater than 1.
pub fn rational_natural_pair_gen_var_2() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen_var_1,
        &random_rational_natural_pair_gen_var_2,
        &special_random_rational_natural_pair_gen_var_2,
    )
}

// All `(Rational, Natural)` where the `Natural` is positive.
pub fn rational_natural_pair_gen_var_3() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen_var_2,
        &random_rational_natural_pair_gen_var_3,
        &special_random_rational_natural_pair_gen_var_3,
    )
}

// All `(Rational, Natural)` where the `Natural` is small and positive.
pub fn rational_natural_pair_gen_var_4() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen_var_3,
        &random_rational_natural_pair_gen_var_4,
        &special_random_rational_natural_pair_gen_var_4,
    )
}

// (x, n) with n at least the denominator of x: valid inputs of Rational::farey_neighbors
pub fn rational_natural_pair_gen_var_5() -> Generator<(Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_pair_gen_var_4,
        &random_rational_natural_pair_gen_var_5,
        &special_random_rational_natural_pair_gen_var_5,
    )
}

// -- (Rational, Natural, Natural) --

pub fn rational_natural_natural_triple_gen() -> Generator<(Rational, Natural, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_natural_triple_gen,
        &random_rational_natural_natural_triple_gen,
        &special_random_rational_natural_natural_triple_gen,
    )
}

// All `(Rational, Natural, Natural)` where the both `Natural`s are positive and the first `Natural`
// is smaller than the second.
pub fn rational_natural_natural_triple_gen_var_1() -> Generator<(Rational, Natural, Natural)> {
    Generator::new(
        &exhaustive_rational_natural_natural_triple_gen_var_1,
        &random_rational_natural_natural_triple_gen_var_1,
        &special_random_rational_natural_natural_triple_gen_var_1,
    )
}

// -- (Rational, PrimitiveFloat) --

pub fn rational_primitive_float_pair_gen<T: PrimitiveFloat>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_primitive_float_pair_gen,
        &random_rational_primitive_float_pair_gen,
        &special_random_rational_primitive_float_pair_gen,
    )
}

pub fn rational_primitive_float_pair_gen_rm<T: PrimitiveFloat>()
-> Generator<((rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_rm(exhaustive_rational_primitive_float_pair_gen()),
        &|config| rational_pair_1_rm(random_rational_primitive_float_pair_gen(config)),
        &|config| rational_pair_1_rm(special_random_rational_primitive_float_pair_gen(config)),
    )
}

// -- (PrimitiveFloat, PrimitiveFloat, PrimitiveFloat, Rational) --

pub fn primitive_float_primitive_float_primitive_float_rational_quadruple_gen<T: PrimitiveFloat>()
-> Generator<(T, T, T, Rational)> {
    Generator::new(
        &exhaustive_primitive_float_primitive_float_primitive_float_rational_quadruple_gen,
        &random_primitive_float_primitive_float_primitive_float_rational_quadruple_gen,
        &special_random_primitive_float_primitive_float_primitive_float_rational_quadruple_gen,
    )
}

// -- (Rational, PrimitiveFloat, PrimitiveFloat) --

pub fn rational_primitive_float_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Rational, T, T)> {
    Generator::new(
        &exhaustive_rational_primitive_float_primitive_float_triple_gen,
        &random_rational_primitive_float_primitive_float_triple_gen,
        &special_random_rational_primitive_float_primitive_float_triple_gen,
    )
}

// -- (Rational, PrimitiveSigned) --

pub fn rational_signed_pair_gen<T: PrimitiveSigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_signed_pair_gen,
        &random_rational_primitive_int_pair_gen,
        &special_random_rational_signed_pair_gen,
    )
}

pub fn rational_signed_pair_gen_rm<T: PrimitiveSigned>()
-> Generator<((rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_rm(exhaustive_rational_signed_pair_gen()),
        &|config| rational_pair_1_rm(random_rational_primitive_int_pair_gen(config)),
        &|config| rational_pair_1_rm(special_random_rational_signed_pair_gen(config)),
    )
}

// All `(Rational, T)` where `T` is small and signed.
pub fn rational_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_signed_pair_gen_var_1,
        &random_rational_signed_pair_gen_var_1,
        &special_random_rational_signed_pair_gen_var_1,
    )
}

pub fn rational_signed_pair_gen_var_1_rm<T: PrimitiveSigned>()
-> Generator<((rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_rm(exhaustive_rational_signed_pair_gen_var_1()),
        &|config| rational_pair_1_rm(random_rational_signed_pair_gen_var_1(config)),
        &|config| rational_pair_1_rm(special_random_rational_signed_pair_gen_var_1(config)),
    )
}

// All `(Rational, T)` where `T` is small and signed, and if the `Rational` is zero then the `T` is
// non-negative.
pub fn rational_signed_pair_gen_var_2<T: PrimitiveSigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_signed_pair_gen_var_2,
        &random_rational_signed_pair_gen_var_2,
        &special_random_rational_signed_pair_gen_var_2,
    )
}

pub fn rational_signed_pair_gen_var_2_nrm<T: PrimitiveSigned>()
-> Generator<((BigRational, T), (rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_nrm(exhaustive_rational_signed_pair_gen_var_2()),
        &|config| rational_pair_1_nrm(random_rational_signed_pair_gen_var_2(config)),
        &|config| rational_pair_1_nrm(special_random_rational_signed_pair_gen_var_2(config)),
    )
}

// All `(Rational, T)` where `T` is small and signed, and the `Rational` divided by 2 to the power
// of the `T` is not an integer.
pub fn rational_signed_pair_gen_var_3<T: PrimitiveSigned>() -> Generator<(Rational, T)>
where
    for<'a> &'a Rational: Shr<T, Output = Rational>,
{
    Generator::new(
        &exhaustive_rational_signed_pair_gen_var_3,
        &random_rational_signed_pair_gen_var_3,
        &special_random_rational_signed_pair_gen_var_3,
    )
}

// All `(Rational, T)` where `T` is signed, small, and nonzero, and either the `Rational` is
// non-negative or the `T` is odd, and either the `Rational` is nonzero or the `T` is positive.
pub fn rational_signed_pair_gen_var_4<T: PrimitiveSigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_signed_pair_gen_var_4,
        &random_rational_signed_pair_gen_var_4,
        &special_random_rational_signed_pair_gen_var_4,
    )
}

// All `(Rational, T)` where the `Rational` is positive and the `T` is small, signed, and nonzero.
pub fn rational_signed_pair_gen_var_5<T: PrimitiveSigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_signed_pair_gen_var_5,
        &random_rational_signed_pair_gen_var_5,
        &special_random_rational_signed_pair_gen_var_5,
    )
}

// -- (Rational, PrimitiveSigned, RoundingMode) --

// All `(Rational, i64, RoundingMode)` where the triple is a valid input to
// `Rational::round_to_multiple_of_power_of_2`.
pub fn rational_signed_rounding_mode_triple_gen_var_1() -> Generator<(Rational, i64, RoundingMode)>
{
    Generator::new(
        &exhaustive_rational_signed_rounding_mode_triple_gen_var_1,
        &random_rational_signed_rounding_mode_triple_gen_var_1,
        &special_random_rational_signed_rounding_mode_triple_gen_var_1,
    )
}

// var 2 is in malachite-float.

// -- (Rational, PrimitiveSigned, PrimitiveSigned) --

pub fn rational_signed_signed_triple_gen<T: PrimitiveSigned>() -> Generator<(Rational, T, T)> {
    Generator::new(
        &exhaustive_rational_signed_signed_triple_gen,
        &random_rational_primitive_int_primitive_int_triple_gen,
        &special_random_rational_signed_signed_triple_gen,
    )
}

// All `(Rational, T, T)` where `T` is signed, both `T`s are small, and if either `T` is negative,
// the `Rational` is nonzero.
pub fn rational_signed_signed_triple_gen_var_1<T: PrimitiveSigned>() -> Generator<(Rational, T, T)>
{
    Generator::new(
        &exhaustive_rational_signed_signed_triple_gen_var_1,
        &random_rational_signed_signed_triple_gen_var_1,
        &special_random_rational_signed_signed_triple_gen_var_1,
    )
}

// -- (Rational, PrimitiveSigned, PrimitiveUnsigned) --

// All `(Rational, T, U)` where `T` is small and signed, and positive and `U` is small, unsigned,
// and positive.
pub fn rational_signed_unsigned_triple_gen_var_1<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Rational, T, U)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_triple_gen_var_1,
        &random_rational_signed_unsigned_triple_gen_var_1,
        &special_random_rational_signed_unsigned_triple_gen_var_1,
    )
}

// All `(Rational, T, U)` where `T` is small, signed, and nonzero, and `U` is small, unsigned, and
// positive.
pub fn rational_signed_unsigned_triple_gen_var_2<T: PrimitiveSigned, U: PrimitiveUnsigned>()
-> Generator<(Rational, T, U)> {
    Generator::new(
        &exhaustive_rational_signed_unsigned_triple_gen_var_2,
        &random_rational_signed_unsigned_triple_gen_var_2,
        &special_random_rational_signed_unsigned_triple_gen_var_2,
    )
}

// -- (Rational, PrimitiveUnsigned) --

pub fn rational_unsigned_pair_gen<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen,
        &random_rational_primitive_int_pair_gen,
        &special_random_rational_unsigned_pair_gen,
    )
}

pub fn rational_unsigned_pair_gen_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_rm(exhaustive_rational_unsigned_pair_gen()),
        &|config| rational_pair_1_rm(random_rational_primitive_int_pair_gen(config)),
        &|config| rational_pair_1_rm(special_random_rational_unsigned_pair_gen(config)),
    )
}

// All `(Rational, T)` where `T` is small and unsigned.
pub fn rational_unsigned_pair_gen_var_1<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_1,
        &random_rational_unsigned_pair_gen_var_1,
        &special_random_rational_unsigned_pair_gen_var_1,
    )
}

pub fn rational_unsigned_pair_gen_var_1_rm<T: PrimitiveUnsigned>()
-> Generator<((rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_rm(exhaustive_rational_unsigned_pair_gen_var_1()),
        &|config| rational_pair_1_rm(random_rational_unsigned_pair_gen_var_1(config)),
        &|config| rational_pair_1_rm(special_random_rational_unsigned_pair_gen_var_1(config)),
    )
}

pub fn rational_unsigned_pair_gen_var_1_nrm<T: PrimitiveUnsigned>()
-> Generator<((BigRational, T), (rug::Rational, T), (Rational, T))> {
    Generator::new(
        &|| rational_pair_1_nrm(exhaustive_rational_unsigned_pair_gen_var_1()),
        &|config| rational_pair_1_nrm(random_rational_unsigned_pair_gen_var_1(config)),
        &|config| rational_pair_1_nrm(special_random_rational_unsigned_pair_gen_var_1(config)),
    )
}

// All `(Rational, T)` where the `T` is small, unsigned, and positive, and the `Rational` has a
// small numerator and denominator.
pub fn rational_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new_no_special(
        &exhaustive_rational_unsigned_pair_gen_var_2,
        &random_rational_unsigned_pair_gen_var_2,
    )
}

// All `(Rational, T)` where the `T` is small, unsigned, and positive.
pub fn rational_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_2,
        &random_rational_unsigned_pair_gen_var_3,
        &special_random_rational_unsigned_pair_gen_var_2,
    )
}

// All `(Rational, T)` where `T` is unsigned, small, and positive, and either the `Rational` is
// non-negative or the `T` is odd.
pub fn rational_unsigned_pair_gen_var_4<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_3,
        &random_rational_unsigned_pair_gen_var_4,
        &special_random_rational_unsigned_pair_gen_var_3,
    )
}

// All `(Rational, u8)`s where the `u8` is between 2 and 36, inclusive.
pub fn rational_unsigned_pair_gen_var_5() -> Generator<(Rational, u8)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_4,
        &random_rational_unsigned_pair_gen_var_5,
        &special_random_rational_unsigned_pair_gen_var_4,
    )
}

// All `(Rational, u8)`s where the numerator and denominator of the `Rational` is small and the `u8`
// is between 2 and 36, inclusive.
pub fn rational_unsigned_pair_gen_var_6() -> Generator<(Rational, u8)> {
    Generator::new_no_special(
        &exhaustive_rational_unsigned_pair_gen_var_4,
        &random_rational_unsigned_pair_gen_var_6,
    )
}

// All `(Rational, T)` where the `Rational` is nonzero and the `T` is small, unsigned, and positive.
pub fn rational_unsigned_pair_gen_var_7<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_5,
        &random_rational_unsigned_pair_gen_var_7,
        &special_random_rational_unsigned_pair_gen_var_5,
    )
}

// All `(Rational, T)` where the `Rational` is non-negative and the `T` is small, unsigned, and
// positive.
pub fn rational_unsigned_pair_gen_var_8<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_6,
        &random_rational_unsigned_pair_gen_var_8,
        &special_random_rational_unsigned_pair_gen_var_6,
    )
}

// All `(Rational, T)` where the `Rational` is positive and the `T` is small, unsigned, and greater
// than 1.
pub fn rational_unsigned_pair_gen_var_9<T: PrimitiveUnsigned>() -> Generator<(Rational, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_7,
        &random_rational_unsigned_pair_gen_var_9,
        &special_random_rational_unsigned_pair_gen_var_7,
    )
}

// All `(Rational, u8)`s where the `u8` is between 2 and 62, inclusive.
pub fn rational_unsigned_pair_gen_var_10() -> Generator<(Rational, u8)> {
    Generator::new(
        &exhaustive_rational_unsigned_pair_gen_var_8,
        &random_rational_unsigned_pair_gen_var_10,
        &special_random_rational_unsigned_pair_gen_var_8,
    )
}

// -- (Rational, PrimitiveUnsigned, PrimitiveUnsigned) --

pub fn rational_unsigned_unsigned_triple_gen<T: PrimitiveUnsigned>() -> Generator<(Rational, T, T)>
{
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_triple_gen,
        &random_rational_primitive_int_primitive_int_triple_gen,
        &special_random_rational_unsigned_unsigned_triple_gen,
    )
}

// All `(Rational, T, T)` where `T` is unsigned and both `T`s are small.
pub fn rational_unsigned_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Rational, T, T)> {
    Generator::new(
        &exhaustive_rational_unsigned_unsigned_triple_gen_var_1,
        &random_rational_unsigned_unsigned_triple_gen_var_1,
        &special_random_rational_unsigned_unsigned_triple_gen_var_1,
    )
}

// -- (Rational, Rational) --

pub fn rational_pair_gen() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen,
        &random_rational_pair_gen,
        &special_random_rational_pair_gen,
    )
}

pub fn rational_pair_gen_rm() -> Generator<((rug::Rational, rug::Rational), (Rational, Rational))> {
    Generator::new(
        &|| rational_pair_rm(exhaustive_rational_pair_gen()),
        &|config| rational_pair_rm(random_rational_pair_gen(config)),
        &|config| rational_pair_rm(special_random_rational_pair_gen(config)),
    )
}

pub fn rational_pair_gen_nm() -> Generator<((BigRational, BigRational), (Rational, Rational))> {
    Generator::new(
        &|| rational_pair_nm(exhaustive_rational_pair_gen()),
        &|config| rational_pair_nm(random_rational_pair_gen(config)),
        &|config| rational_pair_nm(special_random_rational_pair_gen(config)),
    )
}

pub fn rational_pair_gen_nrm() -> Generator<(
    (BigRational, BigRational),
    (rug::Rational, rug::Rational),
    (Rational, Rational),
)> {
    Generator::new(
        &|| rational_pair_nrm(exhaustive_rational_pair_gen()),
        &|config| rational_pair_nrm(random_rational_pair_gen(config)),
        &|config| rational_pair_nrm(special_random_rational_pair_gen(config)),
    )
}

// All pairs of `Rational`s where the second `Rational` is nonzero.
pub fn rational_pair_gen_var_1() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_1,
        &random_rational_pair_gen_var_1,
        &special_random_rational_pair_gen_var_1,
    )
}

pub fn rational_pair_gen_var_1_rm()
-> Generator<((rug::Rational, rug::Rational), (Rational, Rational))> {
    Generator::new(
        &|| rational_pair_rm(exhaustive_rational_pair_gen_var_1()),
        &|config| rational_pair_rm(random_rational_pair_gen_var_1(config)),
        &|config| rational_pair_rm(special_random_rational_pair_gen_var_1(config)),
    )
}

pub fn rational_pair_gen_var_1_nm() -> Generator<((BigRational, BigRational), (Rational, Rational))>
{
    Generator::new(
        &|| rational_pair_nm(exhaustive_rational_pair_gen_var_1()),
        &|config| rational_pair_nm(random_rational_pair_gen_var_1(config)),
        &|config| rational_pair_nm(special_random_rational_pair_gen_var_1(config)),
    )
}

pub fn rational_pair_gen_var_1_nrm() -> Generator<(
    (BigRational, BigRational),
    (rug::Rational, rug::Rational),
    (Rational, Rational),
)> {
    Generator::new(
        &|| rational_pair_nrm(exhaustive_rational_pair_gen_var_1()),
        &|config| rational_pair_nrm(random_rational_pair_gen_var_1(config)),
        &|config| rational_pair_nrm(special_random_rational_pair_gen_var_1(config)),
    )
}

// All pairs of `Rational`s where the second is nonzero and the first is not an integer multiple of
// the second.
pub fn rational_pair_gen_var_2() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_2,
        &random_rational_pair_gen_var_2,
        &special_random_rational_pair_gen_var_2,
    )
}

// All pairs of `Rational`s where the first is less than the second.
pub fn rational_pair_gen_var_3() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_3,
        &random_rational_pair_gen_var_3,
        &special_random_rational_pair_gen_var_3,
    )
}

// All pairs of `Rational`s where the first is less than or equal to the second.
pub fn rational_pair_gen_var_4() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_4,
        &random_rational_pair_gen_var_4,
        &special_random_rational_pair_gen_var_4,
    )
}

// All pairs of `Rational`s where the first is less than the second, and the numerators and
// denominators are small.
pub fn rational_pair_gen_var_5() -> Generator<(Rational, Rational)> {
    Generator::new_no_special(
        &exhaustive_rational_pair_gen_var_3,
        &random_rational_pair_gen_var_5,
    )
}

// All pairs of `Rational`s where the first is less than or equal to the second, and the numerators
// and denominators are small.
pub fn rational_pair_gen_var_6() -> Generator<(Rational, Rational)> {
    Generator::new_no_special(
        &exhaustive_rational_pair_gen_var_4,
        &random_rational_pair_gen_var_6,
    )
}

// All pairs of positive `Rational`s where the second `Rational` is not within 1/1000 of 1.
pub fn rational_pair_gen_var_7() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_5,
        &random_rational_pair_gen_var_7,
        &special_random_rational_pair_gen_var_5,
    )
}

// All pairs of nonzero `Rational`s.
pub fn rational_pair_gen_var_8() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_6,
        &random_rational_pair_gen_var_8,
        &special_random_rational_pair_gen_var_6,
    )
}

// (x, y) with x < y and the two very close together, so that their continued fractions share a long
// prefix, at sizes where the accelerated tiers engage.
pub fn rational_pair_gen_var_9() -> Generator<(Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_pair_gen_var_9,
        &random_rational_pair_gen_var_9,
        &special_random_rational_pair_gen_var_9,
    )
}

// -- (Rational, Rational, Integer) --

pub fn rational_rational_integer_triple_gen() -> Generator<(Rational, Rational, Integer)> {
    Generator::new(
        &exhaustive_rational_rational_integer_triple_gen,
        &random_rational_rational_integer_triple_gen,
        &special_random_rational_rational_integer_triple_gen,
    )
}

// -- (Rational, Rational, Natural) --

pub fn rational_rational_natural_triple_gen() -> Generator<(Rational, Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_rational_natural_triple_gen,
        &random_rational_rational_natural_triple_gen,
        &special_random_rational_rational_natural_triple_gen,
    )
}

// All `(Rational, Rational, Natural)` where the `Natural` is positive.
pub fn rational_rational_natural_triple_gen_var_1() -> Generator<(Rational, Rational, Natural)> {
    Generator::new(
        &exhaustive_rational_rational_natural_triple_gen_var_1,
        &random_rational_rational_natural_triple_gen_var_1,
        &special_random_rational_rational_natural_triple_gen_var_1,
    )
}

// -- (Rational, Rational, Natural, Natural) --

// All `(Rational, Rational, Natural, Natural)` where the last `Natural` is positive.
pub fn rational_rational_natural_natural_quadruple_gen_var_1()
-> Generator<(Rational, Rational, Natural, Natural)> {
    Generator::new(
        &exhaustive_rational_rational_natural_natural_quadruple_gen_var_1,
        &random_rational_rational_natural_natural_quadruple_gen_var_1,
        &special_random_rational_rational_natural_natural_quadruple_gen_var_1,
    )
}

// -- (Rational, Rational, PrimitiveFloat) --

pub fn rational_rational_primitive_float_triple_gen<T: PrimitiveFloat>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_primitive_float_triple_gen,
        &random_rational_rational_primitive_float_triple_gen,
        &special_random_rational_rational_primitive_float_triple_gen,
    )
}

// -- (Rational, Rational, PrimitiveUnsigned) --

pub fn rational_rational_unsigned_triple_gen<T: PrimitiveUnsigned>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_triple_gen,
        &random_rational_rational_primitive_int_triple_gen,
        &special_random_rational_rational_unsigned_triple_gen,
    )
}

// All `(Rational, Rational, T)` where `T` is unsigned and small.
pub fn rational_rational_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_unsigned_triple_gen_var_1,
        &random_rational_rational_unsigned_triple_gen_var_1,
        &special_random_rational_rational_unsigned_triple_gen_var_1,
    )
}

// All `(Rational, Rational, Rational, T)` where `T` is unsigned and small.
pub fn rational_rational_rational_unsigned_quadruple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(Rational, Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_rational_unsigned_quadruple_gen_var_1,
        &random_rational_rational_rational_unsigned_quadruple_gen_var_1,
        &special_random_rational_rational_rational_unsigned_quadruple_gen_var_1,
    )
}

// All `(Rational, Rational, T)` where `T` is positive, unsigned, and small.
pub fn rational_rational_unsigned_triple_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_primitive_int_triple_gen_var_1,
        &random_rational_rational_unsigned_triple_gen_var_2,
        &special_random_rational_rational_unsigned_triple_gen_var_2,
    )
}

// -- (Rational, Rational, PrimitiveSigned) --

pub fn rational_rational_signed_triple_gen<T: PrimitiveSigned>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_signed_triple_gen,
        &random_rational_rational_primitive_int_triple_gen,
        &special_random_rational_rational_signed_triple_gen,
    )
}

// All `(Rational, Rational, T)` where `T` is signed and small, and if `T` is negative, neither
// `Rational` is zero.
pub fn rational_rational_signed_triple_gen_var_1<T: PrimitiveSigned>()
-> Generator<(Rational, Rational, T)> {
    Generator::new(
        &exhaustive_rational_rational_signed_triple_gen_var_1,
        &random_rational_rational_signed_triple_gen_var_1,
        &special_random_rational_rational_signed_triple_gen_var_1,
    )
}

// -- (Rational, Rational, Rational) --

pub fn rational_triple_gen() -> Generator<(Rational, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_triple_gen,
        &random_rational_triple_gen,
        &special_random_rational_triple_gen,
    )
}

// -- (Rational, Rational, Rational, Rational) --

pub fn rational_quadruple_gen() -> Generator<(Rational, Rational, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_quadruple_gen,
        &random_rational_quadruple_gen,
        &special_random_rational_quadruple_gen,
    )
}

// All triples of `Rational` where the last `Rational` is nonzero.
pub fn rational_triple_gen_var_1() -> Generator<(Rational, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_triple_gen_var_1,
        &random_rational_triple_gen_var_1,
        &special_random_rational_triple_gen_var_1,
    )
}

// All triples of `Rational`s `(x, y, z)` where x < y < z.
pub fn rational_triple_gen_var_2() -> Generator<(Rational, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_triple_gen_var_2,
        &random_rational_triple_gen_var_2,
        &special_random_rational_triple_gen_var_2,
    )
}

// All triples of `Rational`s `(x, y, z)` where x <= y <= z.
pub fn rational_triple_gen_var_3() -> Generator<(Rational, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_triple_gen_var_3,
        &random_rational_triple_gen_var_3,
        &special_random_rational_triple_gen_var_3,
    )
}

// -- (Rational, Rational, RoundingMode) --

// All `(Rational, Rational, RoundingMode)` triples that are a valid input to
// `Rational::round_to_multiple`.
pub fn rational_rational_rounding_mode_triple_gen_var_1()
-> Generator<(Rational, Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rational_rounding_mode_triple_gen_var_1,
        &random_rational_rational_rounding_mode_triple_gen_var_1,
        &special_random_rational_rational_rounding_mode_triple_gen_var_1,
    )
}

// -- (Rational, RoundingMode) --

pub fn rational_rounding_mode_pair_gen() -> Generator<(Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen,
        &random_rational_rounding_mode_pair_gen,
        &special_random_rational_rounding_mode_pair_gen,
    )
}

// All `(Rational, RoundingMode)` pairs that are valid inputs to `Natural::rounding_from(Rational)`.
pub fn rational_rounding_mode_pair_gen_var_1() -> Generator<(Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_1,
        &random_rational_rounding_mode_pair_gen_var_1,
        &special_random_rational_rounding_mode_pair_gen_var_1,
    )
}

// All `(Rational, RoundingMode)` pairs that are valid inputs to `Integer::rounding_from(Rational)`.
pub fn rational_rounding_mode_pair_gen_var_2() -> Generator<(Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_2,
        &random_rational_rounding_mode_pair_gen_var_2,
        &special_random_rational_rounding_mode_pair_gen_var_2,
    )
}

// All `(Rational, RoundingMode)` pairs that are valid inputs to `T::rounding_from(Rational)` for an
// primitive integer type `T`.
pub fn rational_rounding_mode_pair_gen_var_3<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveInt,
>() -> Generator<(Rational, RoundingMode)>
where
    Rational: PartialOrd<T>,
{
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_3::<T>,
        &random_rational_rounding_mode_pair_gen_var_3::<T>,
        &special_random_rational_rounding_mode_pair_gen_var_3::<T>,
    )
}

// All `(Rational, RoundingMode)` pairs where the `Rational` is nonzero.
pub fn rational_rounding_mode_pair_gen_var_4() -> Generator<(Rational, RoundingMode)> {
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_4,
        &random_rational_rounding_mode_pair_gen_var_4,
        &special_random_rational_rounding_mode_pair_gen_var_4,
    )
}

// All `(Rational, RoundingMode)` pairs that are valid inputs to `T::rounding_from(Rational)` for an
// primitive float type `T`.
pub fn rational_rounding_mode_pair_gen_var_5<
    T: for<'a> ConvertibleFrom<&'a Rational> + PrimitiveFloat,
>() -> Generator<(Rational, RoundingMode)>
where
    Rational: TryFrom<T>,
{
    Generator::new(
        &exhaustive_rational_rounding_mode_pair_gen_var_5::<T>,
        &random_rational_rounding_mode_pair_gen_var_5::<T>,
        &special_random_rational_rounding_mode_pair_gen_var_5::<T>,
    )
}

// var 6 is in malachite-float.

// -- (Rational, String) --

// All `(Rational, String)` where the `String` is a valid single-conversion `%Q` printf format
// string, for `gmp_format` with a `Rational`.
pub fn rational_string_pair_gen_var_1() -> Generator<(Rational, String)> {
    Generator::new(
        &exhaustive_rational_string_pair_gen_var_1,
        &random_rational_string_pair_gen_var_1,
        &special_random_rational_string_pair_gen_var_1,
    )
}

// -- (Rational, ToSciOptions) --

pub fn rational_to_sci_options_pair_gen() -> Generator<(Rational, ToSciOptions)> {
    Generator::new(
        &exhaustive_rational_to_sci_options_pair_gen,
        &random_rational_to_sci_options_pair_gen,
        &special_random_rational_to_sci_options_pair_gen,
    )
}

// All `(Rational, ToSciOptions)` pairs where the `Rational` can be formatted using the options.
pub fn rational_to_sci_options_pair_gen_var_1() -> Generator<(Rational, ToSciOptions)> {
    Generator::new(
        &exhaustive_rational_to_sci_options_pair_gen_var_1,
        &random_rational_to_sci_options_pair_gen_var_1,
        &special_random_rational_to_sci_options_pair_gen_var_1,
    )
}

// -- String --

// vars 1 through 10 are in malachite-base.

// All `String`s that are produced by serializing a `Rational` into json.
pub fn string_gen_var_11() -> Generator<String> {
    Generator::new(
        &exhaustive_string_gen_var_11,
        &random_string_gen_var_11,
        &special_random_string_gen_var_2,
    )
}

// All `String`s that are produced by converting a `Rational` to a string.
pub fn string_gen_var_12() -> Generator<String> {
    Generator::new(
        &exhaustive_string_gen_var_12,
        &random_string_gen_var_12,
        &special_random_string_gen_var_3,
    )
}

// var 13 is in malachite-base.

// -- (String, String, String) --

// vars 1 through 2 are in malachite-nz.

// All triples of `String`s corresponding to the serialization of a `num::BigRational`, a
// `rug::Rational`, and a `Rational`, respectively, into a JSON string. The three numbers have the
// same value.
pub fn string_triple_gen_var_3() -> Generator<(String, String, String)> {
    Generator::new(
        &exhaustive_string_triple_gen_var_3,
        &random_string_triple_gen_var_3,
        &special_random_string_triple_gen_var_3,
    )
}

// -- Vec<GaussianRational> --

pub fn gaussian_rational_vec_gen() -> Generator<Vec<GaussianRational>> {
    Generator::new(
        &exhaustive_gaussian_rational_vec_gen,
        &random_gaussian_rational_vec_gen,
        &special_random_gaussian_rational_vec_gen,
    )
}

// -- RationalMatrix --

// A matrix paired with each of its positions, row by row.
pub(crate) fn rational_matrix_positions(
    m: RationalMatrix,
) -> impl Iterator<Item = (RationalMatrix, usize, usize)> {
    let (height, width) = (usize::exact_from(m.height()), usize::exact_from(m.width()));
    (0..height).flat_map(move |i| {
        let m = m.clone();
        (0..width).map(move |j| (m.clone(), i, j))
    })
}

pub fn rational_matrix_gen() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen,
        &random_rational_matrix_gen,
        &special_random_rational_matrix_gen,
    )
}

// All `RationalMatrix`s with one more column than rows, whose rows are $n - 1$ vectors of dimension
// $n$.
pub fn rational_matrix_gen_var_5() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen_var_5,
        &random_rational_matrix_gen_var_5,
        &special_random_rational_matrix_gen_var_5,
    )
}

// All `(m, i, j)` with `i` and `j` column indices of `m`.
pub fn rational_matrix_unsigned_unsigned_triple_gen_var_3() -> Generator<(RationalMatrix, u64, u64)>
{
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_3,
        &random_rational_matrix_unsigned_unsigned_triple_gen_var_3,
        &special_random_rational_matrix_unsigned_unsigned_triple_gen_var_3,
    )
}

// All `(m, i, j)` with `i` and `j` row indices of `m`.
pub fn rational_matrix_unsigned_unsigned_triple_gen_var_2() -> Generator<(RationalMatrix, u64, u64)>
{
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_2,
        &random_rational_matrix_unsigned_unsigned_triple_gen_var_2,
        &special_random_rational_matrix_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(m, r1, r2, c1, c2)` such that `r1..r2` and `c1..c2` are the row and column ranges of a
// window of `m`.
pub fn rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1()
-> Generator<(RationalMatrix, u64, u64, u64, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &random_rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
        &special_random_rational_matrix_unsigned_unsigned_unsigned_unsigned_quintuple_gen_var_1,
    )
}

// All `(m, w, i, j)` such that `w` fits in `m` with its top-left element in row `i` and column `j`.
pub fn rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1()
-> Generator<(RationalMatrix, RationalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &random_rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1,
        &special_random_rational_matrix_rational_matrix_unsigned_unsigned_quadruple_gen_var_1,
    )
}

pub fn rational_matrix_integer_matrix_pair_gen() -> Generator<(RationalMatrix, IntegerMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_integer_matrix_pair_gen,
        &random_rational_matrix_integer_matrix_pair_gen,
        &special_random_rational_matrix_integer_matrix_pair_gen,
    )
}

pub fn rational_matrix_natural_matrix_pair_gen() -> Generator<(RationalMatrix, NaturalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_natural_matrix_pair_gen,
        &random_rational_matrix_natural_matrix_pair_gen,
        &special_random_rational_matrix_natural_matrix_pair_gen,
    )
}

pub fn rational_matrix_unsigned_matrix_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(RationalMatrix, UnsignedMatrix<T>)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_matrix_pair_gen,
        &random_rational_matrix_unsigned_matrix_pair_gen,
        &special_random_rational_matrix_unsigned_matrix_pair_gen,
    )
}

// All square `RationalMatrix`s.
pub fn rational_matrix_gen_var_1() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen_var_1,
        &random_rational_matrix_gen_var_1,
        &special_random_rational_matrix_gen_var_1,
    )
}

pub fn rational_matrix_pair_gen() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen,
        &random_rational_matrix_pair_gen,
        &special_random_rational_matrix_pair_gen,
    )
}

pub fn rational_matrix_rational_pair_gen() -> Generator<(RationalMatrix, Rational)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_pair_gen,
        &random_rational_matrix_rational_pair_gen,
        &special_random_rational_matrix_rational_pair_gen,
    )
}

// All `(a, c)` where `a` is a `RationalMatrix` and `c` is a nonzero `Rational`.
pub fn rational_matrix_rational_pair_gen_var_1() -> Generator<(RationalMatrix, Rational)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_pair_gen_var_1,
        &random_rational_matrix_rational_pair_gen_var_1,
        &special_random_rational_matrix_rational_pair_gen_var_1,
    )
}

// All `(a, r, d)` where `a` is a square `RationalMatrix` and `r` is one of its row indices.
pub fn rational_matrix_unsigned_rational_triple_gen_var_1()
-> Generator<(RationalMatrix, u64, Rational)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_rational_triple_gen_var_1,
        &random_rational_matrix_unsigned_rational_triple_gen_var_1,
        &special_random_rational_matrix_unsigned_rational_triple_gen_var_1,
    )
}

// All `(a, r, d)` where `a` is a square `RationalMatrix` and `r` is one of its row indices, with
// small elements in the random modes, for linear algebra.
pub fn rational_matrix_unsigned_rational_triple_gen_var_2()
-> Generator<(RationalMatrix, u64, Rational)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_rational_triple_gen_var_2,
        &random_rational_matrix_unsigned_rational_triple_gen_var_2,
        &special_random_rational_matrix_unsigned_rational_triple_gen_var_2,
    )
}

pub fn rational_matrix_triple_gen() -> Generator<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_triple_gen,
        &random_rational_matrix_triple_gen,
        &special_random_rational_matrix_triple_gen,
    )
}

// All pairs of `RationalMatrix`s of the same shape.
pub fn rational_matrix_pair_gen_var_1() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_1,
        &random_rational_matrix_pair_gen_var_1,
        &special_random_rational_matrix_pair_gen_var_1,
    )
}

// All `(RationalMatrix, RationalMatrix, Rational)` where the matrices have the same shape.
pub fn rational_matrix_rational_matrix_rational_triple_gen_var_1()
-> Generator<(RationalMatrix, RationalMatrix, Rational)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_matrix_rational_triple_gen_var_1,
        &random_rational_matrix_rational_matrix_rational_triple_gen_var_1,
        &special_random_rational_matrix_rational_matrix_rational_triple_gen_var_1,
    )
}

// All pairs of `RationalMatrix`s of the same width.
pub fn rational_matrix_pair_gen_var_2() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_2,
        &random_rational_matrix_pair_gen_var_2,
        &special_random_rational_matrix_pair_gen_var_2,
    )
}

// All pairs of `RationalMatrix`s of the same height.
pub fn rational_matrix_pair_gen_var_3() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_3,
        &random_rational_matrix_pair_gen_var_3,
        &special_random_rational_matrix_pair_gen_var_3,
    )
}

// All `RationalMatrix`s, with small elements in the random modes, for linear algebra.
pub fn rational_matrix_gen_var_3() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen_var_3,
        &random_rational_matrix_gen_var_3,
        &special_random_rational_matrix_gen_var_3,
    )
}

// All square `RationalMatrix`s, with small elements in the random modes, for linear algebra.
pub fn rational_matrix_gen_var_2() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen_var_2,
        &random_rational_matrix_gen_var_2,
        &special_random_rational_matrix_gen_var_2,
    )
}

// All `(RationalMatrix, u64, u64)` where the matrix is square, with small elements in the random
// modes, and the `u64`s are a row index and a column index of it.
pub fn rational_matrix_unsigned_unsigned_triple_gen_var_4() -> Generator<(RationalMatrix, u64, u64)>
{
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_4,
        &random_rational_matrix_unsigned_unsigned_triple_gen_var_4,
        &special_random_rational_matrix_unsigned_unsigned_triple_gen_var_4,
    )
}

// All square `RationalMatrix`s of dimension at most 8, small enough for computing permanents by
// summing over permutations.
pub fn rational_matrix_gen_var_4() -> Generator<RationalMatrix> {
    Generator::new(
        &exhaustive_rational_matrix_gen_var_4,
        &random_rational_matrix_gen_var_4,
        &special_random_rational_matrix_gen_var_4,
    )
}

// All pairs of `RationalMatrix`s of the same height, with small elements in the random modes, for
// linear algebra.
pub fn rational_matrix_pair_gen_var_6() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_6,
        &random_rational_matrix_pair_gen_var_6,
        &special_random_rational_matrix_pair_gen_var_6,
    )
}

// All `(RationalMatrix, RationalVector)` where the vector's dimension is the height of the matrix,
// with small elements in the random modes, for linear algebra.
pub fn rational_matrix_rational_vector_pair_gen_var_3()
-> Generator<(RationalMatrix, RationalVector)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_vector_pair_gen_var_3,
        &random_rational_matrix_rational_vector_pair_gen_var_3,
        &special_random_rational_matrix_rational_vector_pair_gen_var_3,
    )
}

// All pairs of `RationalMatrix`s where the first is square and the second has the same height, as
// for the coefficient matrix and right-hand side of a linear system. The random modes generate
// small elements, since solving clears the denominators of whole rows.
pub fn rational_matrix_pair_gen_var_5() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_5,
        &random_rational_matrix_pair_gen_var_5,
        &special_random_rational_matrix_pair_gen_var_5,
    )
}

// All pairs of `RationalMatrix`s that can be multiplied: the width of the first is the height of
// the second.
pub fn rational_matrix_pair_gen_var_4() -> Generator<(RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_pair_gen_var_4,
        &random_rational_matrix_pair_gen_var_4,
        &special_random_rational_matrix_pair_gen_var_4,
    )
}

// All `(IntegerMatrix, RationalMatrix)` that can be multiplied: the width of the first is the
// height of the second.
pub fn integer_matrix_rational_matrix_pair_gen_var_1() -> Generator<(IntegerMatrix, RationalMatrix)>
{
    Generator::new(
        &exhaustive_integer_matrix_rational_matrix_pair_gen_var_1,
        &random_integer_matrix_rational_matrix_pair_gen_var_1,
        &special_random_integer_matrix_rational_matrix_pair_gen_var_1,
    )
}

// All `(RationalMatrix, IntegerMatrix)` that can be multiplied: the width of the first is the
// height of the second.
pub fn rational_matrix_integer_matrix_pair_gen_var_1() -> Generator<(RationalMatrix, IntegerMatrix)>
{
    Generator::new(
        &exhaustive_rational_matrix_integer_matrix_pair_gen_var_1,
        &random_rational_matrix_integer_matrix_pair_gen_var_1,
        &special_random_rational_matrix_integer_matrix_pair_gen_var_1,
    )
}

// All `(RationalMatrix, RationalVector)` where the vector's dimension is the height of the matrix.
pub fn rational_matrix_rational_vector_pair_gen_var_2()
-> Generator<(RationalMatrix, RationalVector)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_vector_pair_gen_var_2,
        &random_rational_matrix_rational_vector_pair_gen_var_2,
        &special_random_rational_matrix_rational_vector_pair_gen_var_2,
    )
}

// All `(RationalMatrix, RationalVector)` where the vector's dimension is the width of the matrix.
pub fn rational_matrix_rational_vector_pair_gen_var_1()
-> Generator<(RationalMatrix, RationalVector)> {
    Generator::new(
        &exhaustive_rational_matrix_rational_vector_pair_gen_var_1,
        &random_rational_matrix_rational_vector_pair_gen_var_1,
        &special_random_rational_matrix_rational_vector_pair_gen_var_1,
    )
}

// All triples of `RationalMatrix`s of the same shape.
pub fn rational_matrix_triple_gen_var_1()
-> Generator<(RationalMatrix, RationalMatrix, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_matrix_triple_gen_var_1,
        &random_rational_matrix_triple_gen_var_1,
        &special_random_rational_matrix_triple_gen_var_1,
    )
}

// All `(m, i, j)` with `i` and `j` any small indices, in or out of range.
pub fn rational_matrix_unsigned_unsigned_triple_gen() -> Generator<(RationalMatrix, u64, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_triple_gen,
        &random_rational_matrix_unsigned_unsigned_triple_gen,
        &special_random_rational_matrix_unsigned_unsigned_triple_gen,
    )
}

// All `(m, i, j)` with `i` a row index and `j` a column index of `m`.
pub fn rational_matrix_unsigned_unsigned_triple_gen_var_1()
-> Generator<(RationalMatrix, usize, usize)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_unsigned_triple_gen_var_1,
        &random_rational_matrix_unsigned_unsigned_triple_gen_var_1,
        &special_random_rational_matrix_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(m, i)` with `i` a row index of `m`.
pub fn rational_matrix_unsigned_pair_gen_var_1() -> Generator<(RationalMatrix, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_pair_gen_var_1,
        &random_rational_matrix_unsigned_pair_gen_var_1,
        &special_random_rational_matrix_unsigned_pair_gen_var_1,
    )
}

// All `(m, i)` with `i` a column index of `m`.
pub fn rational_matrix_unsigned_pair_gen_var_2() -> Generator<(RationalMatrix, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_pair_gen_var_2,
        &random_rational_matrix_unsigned_pair_gen_var_2,
        &special_random_rational_matrix_unsigned_pair_gen_var_2,
    )
}

// All `(RationalMatrix, T)` where `T` is small and signed.
pub fn rational_matrix_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(RationalMatrix, T)>
{
    Generator::new(
        &exhaustive_rational_matrix_signed_pair_gen_var_1,
        &random_rational_matrix_signed_pair_gen_var_1,
        &special_random_rational_matrix_signed_pair_gen_var_1,
    )
}

// All `(RationalMatrix, i64)` pairs, where the matrix is square, the `i64` is a small power, and
// the matrix is nonsingular if the power is negative.
pub fn rational_matrix_signed_pair_gen_var_2() -> Generator<(RationalMatrix, i64)> {
    Generator::new(
        &exhaustive_rational_matrix_signed_pair_gen_var_2,
        &random_rational_matrix_signed_pair_gen_var_2,
        &special_random_rational_matrix_signed_pair_gen_var_2,
    )
}

// All `(RationalMatrix, T)` where `T` is unsigned and small.
pub fn rational_matrix_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(RationalMatrix, T)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_pair_gen_var_3,
        &random_rational_matrix_unsigned_pair_gen_var_3,
        &special_random_rational_matrix_unsigned_pair_gen_var_3,
    )
}

// All `(RationalMatrix, u64)` pairs, where the matrix is square and the `u64` is a small power.
pub fn rational_matrix_unsigned_pair_gen_var_4() -> Generator<(RationalMatrix, u64)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_pair_gen_var_4,
        &random_rational_matrix_unsigned_pair_gen_var_4,
        &special_random_rational_matrix_unsigned_pair_gen_var_4,
    )
}

// All `(m, i, v)` with `i` a row index of `m` and `v` a vector whose dimension is the width of `m`.
pub fn rational_matrix_unsigned_rational_vector_triple_gen_var_1()
-> Generator<(RationalMatrix, u64, RationalVector)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_rational_vector_triple_gen_var_1,
        &random_rational_matrix_unsigned_rational_vector_triple_gen_var_1,
        &special_random_rational_matrix_unsigned_rational_vector_triple_gen_var_1,
    )
}

// All `(m, i, v)` with `i` a column index of `m` and `v` a vector whose dimension is the height of
// `m`.
pub fn rational_matrix_unsigned_rational_vector_triple_gen_var_2()
-> Generator<(RationalMatrix, u64, RationalVector)> {
    Generator::new(
        &exhaustive_rational_matrix_unsigned_rational_vector_triple_gen_var_2,
        &random_rational_matrix_unsigned_rational_vector_triple_gen_var_2,
        &special_random_rational_matrix_unsigned_rational_vector_triple_gen_var_2,
    )
}

// -- RationalVector --

pub fn rational_vector_gen() -> Generator<RationalVector> {
    Generator::new(
        &exhaustive_rational_vector_gen,
        &random_rational_vector_gen,
        &special_random_rational_vector_gen,
    )
}

// All 3-dimensional `RationalVector`s.
pub fn rational_vector_gen_var_1() -> Generator<RationalVector> {
    Generator::new(
        &exhaustive_rational_vector_gen_var_1,
        &random_rational_vector_gen_var_1,
        &special_random_rational_vector_gen_var_1,
    )
}

pub fn rational_vector_pair_gen() -> Generator<(RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_pair_gen,
        &random_rational_vector_pair_gen,
        &special_random_rational_vector_pair_gen,
    )
}

// All indices in [0, dimension).
pub fn rational_vector_unsigned_pair_gen_var_1() -> Generator<(RationalVector, usize)> {
    Generator::new(
        &exhaustive_rational_vector_unsigned_pair_gen_var_1,
        &random_rational_vector_unsigned_pair_gen_var_1,
        &special_random_rational_vector_unsigned_pair_gen_var_1,
    )
}

// All `(RationalVector, T)` where `T` is unsigned and small.
pub fn rational_vector_unsigned_pair_gen_var_2<T: PrimitiveUnsigned>()
-> Generator<(RationalVector, T)> {
    Generator::new(
        &exhaustive_rational_vector_unsigned_pair_gen_var_2,
        &random_rational_vector_unsigned_pair_gen_var_2,
        &special_random_rational_vector_unsigned_pair_gen_var_2,
    )
}

// All `(RationalVector, T)` where `T` is small and signed.
pub fn rational_vector_signed_pair_gen_var_1<T: PrimitiveSigned>() -> Generator<(RationalVector, T)>
{
    Generator::new(
        &exhaustive_rational_vector_signed_pair_gen_var_1,
        &random_rational_vector_signed_pair_gen_var_1,
        &special_random_rational_vector_signed_pair_gen_var_1,
    )
}

pub fn rational_vector_integer_vector_pair_gen() -> Generator<(RationalVector, IntegerVector)> {
    Generator::new(
        &exhaustive_rational_vector_integer_vector_pair_gen,
        &random_rational_vector_integer_vector_pair_gen,
        &special_random_rational_vector_integer_vector_pair_gen,
    )
}

pub fn rational_vector_natural_vector_pair_gen() -> Generator<(RationalVector, NaturalVector)> {
    Generator::new(
        &exhaustive_rational_vector_natural_vector_pair_gen,
        &random_rational_vector_natural_vector_pair_gen,
        &special_random_rational_vector_natural_vector_pair_gen,
    )
}

pub fn rational_vector_unsigned_vector_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(RationalVector, UnsignedVector<T>)> {
    Generator::new(
        &exhaustive_rational_vector_unsigned_vector_pair_gen,
        &random_rational_vector_unsigned_vector_pair_gen,
        &special_random_rational_vector_unsigned_vector_pair_gen,
    )
}

pub fn rational_vector_triple_gen() -> Generator<(RationalVector, RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_triple_gen,
        &random_rational_vector_triple_gen,
        &special_random_rational_vector_triple_gen,
    )
}

// All pairs of `RationalVector`s of the same dimension.
pub fn rational_vector_pair_gen_var_1() -> Generator<(RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_pair_gen_var_1,
        &random_rational_vector_pair_gen_var_1,
        &special_random_rational_vector_pair_gen_var_1,
    )
}

// All `(RationalVector, RationalVector, Rational)` where the vectors have the same dimension.
pub fn rational_vector_rational_vector_rational_triple_gen_var_1()
-> Generator<(RationalVector, RationalVector, Rational)> {
    Generator::new(
        &exhaustive_rational_vector_rational_vector_rational_triple_gen_var_1,
        &random_rational_vector_rational_vector_rational_triple_gen_var_1,
        &special_random_rational_vector_rational_vector_rational_triple_gen_var_1,
    )
}

// All `(RationalVector, RationalVector, Rational, u64)` where the vectors have the same dimension
// and the `u64` is small.
pub fn rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1()
-> Generator<(RationalVector, RationalVector, Rational, u64)> {
    Generator::new(
        &exhaustive_rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1,
        &random_rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1,
        &special_random_rational_vector_rational_vector_rational_unsigned_quadruple_gen_var_1,
    )
}

// All triples of `RationalVector`s of the same dimension.
pub fn rational_vector_triple_gen_var_1()
-> Generator<(RationalVector, RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_triple_gen_var_1,
        &random_rational_vector_triple_gen_var_1,
        &special_random_rational_vector_triple_gen_var_1,
    )
}

// All pairs of 3-dimensional `RationalVector`s.
pub fn rational_vector_pair_gen_var_2() -> Generator<(RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_pair_gen_var_2,
        &random_rational_vector_pair_gen_var_2,
        &special_random_rational_vector_pair_gen_var_2,
    )
}

// All triples of 3-dimensional `RationalVector`s.
pub fn rational_vector_triple_gen_var_2()
-> Generator<(RationalVector, RationalVector, RationalVector)> {
    Generator::new(
        &exhaustive_rational_vector_triple_gen_var_2,
        &random_rational_vector_triple_gen_var_2,
        &special_random_rational_vector_triple_gen_var_2,
    )
}

pub fn rational_vector_rational_pair_gen() -> Generator<(RationalVector, Rational)> {
    Generator::new(
        &exhaustive_rational_vector_rational_pair_gen,
        &random_rational_vector_rational_pair_gen,
        &special_random_rational_vector_rational_pair_gen,
    )
}

// All `(RationalVector, Rational)` where the `Rational` is nonzero.
pub fn rational_vector_rational_pair_gen_var_1() -> Generator<(RationalVector, Rational)> {
    Generator::new(
        &exhaustive_rational_vector_rational_pair_gen_var_1,
        &random_rational_vector_rational_pair_gen_var_1,
        &special_random_rational_vector_rational_pair_gen_var_1,
    )
}

// -- Vec<Rational> --

pub fn rational_vec_gen() -> Generator<Vec<Rational>> {
    Generator::new(
        &exhaustive_rational_vec_gen,
        &random_rational_vec_gen,
        &special_random_rational_vec_gen,
    )
}

pub fn rational_vec_gen_nrm() -> Generator<(Vec<BigRational>, Vec<rug::Rational>, Vec<Rational>)> {
    Generator::new(
        &|| rational_vec_nrm(exhaustive_rational_vec_gen()),
        &|config| rational_vec_nrm(random_rational_vec_gen(config)),
        &|config| rational_vec_nrm(special_random_rational_vec_gen(config)),
    )
}

pub mod common;
pub mod exhaustive;
pub mod random;
pub mod special_random;

pub fn rational_polynomial_gen() -> Generator<RationalPolynomial> {
    Generator::new(
        &exhaustive_rational_polynomial_gen,
        &random_rational_polynomial_gen,
        &special_random_rational_polynomial_gen,
    )
}
pub fn rational_polynomial_pair_gen() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen,
        &random_rational_polynomial_pair_gen,
        &special_random_rational_polynomial_pair_gen,
    )
}

// All pairs `(p * q, q)` of `RationalPolynomial`s where `q` is not constant.
pub fn rational_polynomial_pair_gen_var_5() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_5,
        &random_rational_polynomial_pair_gen_var_5,
        &special_random_rational_polynomial_pair_gen_var_5,
    )
}

// All pairs `(p * q, q)` of `RationalPolynomial`s where `q` is nonzero.
pub fn rational_polynomial_pair_gen_var_4() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_4,
        &random_rational_polynomial_pair_gen_var_4,
        &special_random_rational_polynomial_pair_gen_var_4,
    )
}

// All pairs of `RationalPolynomial`s where the second is nonzero.
pub fn rational_polynomial_pair_gen_var_3() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_3,
        &random_rational_polynomial_pair_gen_var_3,
        &special_random_rational_polynomial_pair_gen_var_3,
    )
}

// All pairs of `RationalPolynomial`s where the first has degree at least 4 and the second has
// degree at least 2.
pub fn rational_polynomial_pair_gen_var_1() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_1,
        &random_rational_polynomial_pair_gen_var_1,
        &special_random_rational_polynomial_pair_gen_var_1,
    )
}

// All pairs of `RationalPolynomial`s where the first has degree at least 4 and the second has
// degree 1.
pub fn rational_polynomial_pair_gen_var_2() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_2,
        &random_rational_polynomial_pair_gen_var_2,
        &special_random_rational_polynomial_pair_gen_var_2,
    )
}

// All pairs of `RationalPolynomial`s. In the random modes, both polynomials are multiplied by a
// common random factor, so that their GCDs are often nontrivial.
pub fn rational_polynomial_pair_gen_var_6() -> Generator<(RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_pair_gen_var_6,
        &random_rational_polynomial_pair_gen_var_6,
        &special_random_rational_polynomial_pair_gen_var_6,
    )
}

// All `(RationalPolynomial, RationalPolynomial, u64)` where the `u64` is a small length.
pub fn rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1()
-> Generator<(RationalPolynomial, RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1,
        &random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1,
        &special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_1,
    )
}

// All triples `(p, q, len)` where the constant coefficient of `q` is nonzero and `len` is at most
// 19.
pub fn rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4()
-> Generator<(RationalPolynomial, RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4,
        &random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4,
        &special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_4,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 19.
pub fn rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2()
-> Generator<(RationalPolynomial, RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2,
        &random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2,
        &special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_2,
    )
}

// All `(p, q, len)` where `q` has constant coefficient 0 and `len` is at most 1000.
pub fn rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3()
-> Generator<(RationalPolynomial, RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3,
        &random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3,
        &special_random_rational_polynomial_rational_polynomial_unsigned_triple_gen_var_3,
    )
}

pub fn rational_polynomial_triple_gen()
-> Generator<(RationalPolynomial, RationalPolynomial, RationalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_triple_gen,
        &random_rational_polynomial_triple_gen,
        &special_random_rational_polynomial_triple_gen,
    )
}

pub fn rational_polynomial_unsigned_polynomial_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(RationalPolynomial, UnsignedPolynomial<T>)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_polynomial_pair_gen,
        &random_rational_polynomial_unsigned_polynomial_pair_gen,
        &special_random_rational_polynomial_unsigned_polynomial_pair_gen,
    )
}

// All `(RationalPolynomial, UnsignedPolynomial<T>, u64)` where the `u64` is a small length.
pub fn rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1<T: PrimitiveUnsigned>()
-> Generator<(RationalPolynomial, UnsignedPolynomial<T>, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &random_rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
        &special_random_rational_polynomial_unsigned_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn rational_polynomial_integer_polynomial_pair_gen()
-> Generator<(RationalPolynomial, IntegerPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_integer_polynomial_pair_gen,
        &random_rational_polynomial_integer_polynomial_pair_gen,
        &special_random_rational_polynomial_integer_polynomial_pair_gen,
    )
}

// All `(RationalPolynomial, IntegerPolynomial, u64)` where the `u64` is a small length.
pub fn rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1()
-> Generator<(RationalPolynomial, IntegerPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
        &random_rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
        &special_random_rational_polynomial_integer_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn integer_polynomial_rational_pair_gen() -> Generator<(IntegerPolynomial, Rational)> {
    Generator::new(
        &exhaustive_integer_polynomial_rational_pair_gen,
        &random_integer_polynomial_rational_pair_gen,
        &special_random_integer_polynomial_rational_pair_gen,
    )
}

pub fn integer_polynomial_rational_vec_pair_gen() -> Generator<(IntegerPolynomial, Vec<Rational>)> {
    Generator::new(
        &exhaustive_integer_polynomial_rational_vec_pair_gen,
        &random_integer_polynomial_rational_vec_pair_gen,
        &special_random_integer_polynomial_rational_vec_pair_gen,
    )
}

// The `IntegerPolynomial` has degree at least 40, and the `Rational` is small.
pub fn integer_polynomial_rational_pair_gen_var_1() -> Generator<(IntegerPolynomial, Rational)> {
    Generator::new(
        &exhaustive_integer_polynomial_rational_pair_gen_var_1,
        &random_integer_polynomial_rational_pair_gen_var_1,
        &special_random_integer_polynomial_rational_pair_gen_var_1,
    )
}

pub fn rational_polynomial_natural_polynomial_pair_gen()
-> Generator<(RationalPolynomial, NaturalPolynomial)> {
    Generator::new(
        &exhaustive_rational_polynomial_natural_polynomial_pair_gen,
        &random_rational_polynomial_natural_polynomial_pair_gen,
        &special_random_rational_polynomial_natural_polynomial_pair_gen,
    )
}

// All `(RationalPolynomial, NaturalPolynomial, u64)` where the `u64` is a small length.
pub fn rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1()
-> Generator<(RationalPolynomial, NaturalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &random_rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
        &special_random_rational_polynomial_natural_polynomial_unsigned_triple_gen_var_1,
    )
}

pub fn rational_polynomial_gaussian_rational_pair_gen()
-> Generator<(RationalPolynomial, GaussianRational)> {
    Generator::new(
        &exhaustive_rational_polynomial_gaussian_rational_pair_gen,
        &random_rational_polynomial_gaussian_rational_pair_gen,
        &special_random_rational_polynomial_gaussian_rational_pair_gen,
    )
}

pub fn rational_polynomial_gaussian_integer_pair_gen()
-> Generator<(RationalPolynomial, GaussianInteger)> {
    Generator::new(
        &exhaustive_rational_polynomial_gaussian_integer_pair_gen,
        &random_rational_polynomial_gaussian_integer_pair_gen,
        &special_random_rational_polynomial_gaussian_integer_pair_gen,
    )
}

pub fn rational_polynomial_rational_pair_gen() -> Generator<(RationalPolynomial, Rational)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_pair_gen,
        &random_rational_polynomial_rational_pair_gen,
        &special_random_rational_polynomial_rational_pair_gen,
    )
}

// The `RationalPolynomial` has degree at least 50, so that long polynomials, which take the
// divide-and-conquer path, are common.
pub fn rational_polynomial_rational_pair_gen_var_1() -> Generator<(RationalPolynomial, Rational)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_pair_gen_var_1,
        &random_rational_polynomial_rational_pair_gen_var_1,
        &special_random_rational_polynomial_rational_pair_gen_var_1,
    )
}

// The `Rational` is an integer.
pub fn rational_polynomial_rational_pair_gen_var_2() -> Generator<(RationalPolynomial, Rational)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_pair_gen_var_2,
        &random_rational_polynomial_rational_pair_gen_var_2,
        &special_random_rational_polynomial_rational_pair_gen_var_2,
    )
}

pub fn rational_polynomial_rational_rational_triple_gen()
-> Generator<(RationalPolynomial, Rational, Rational)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_rational_triple_gen,
        &random_rational_polynomial_rational_rational_triple_gen,
        &special_random_rational_polynomial_rational_rational_triple_gen,
    )
}

pub fn rational_polynomial_rational_vec_pair_gen() -> Generator<(RationalPolynomial, Vec<Rational>)>
{
    Generator::new(
        &exhaustive_rational_polynomial_rational_vec_pair_gen,
        &random_rational_polynomial_rational_vec_pair_gen,
        &special_random_rational_polynomial_rational_vec_pair_gen,
    )
}

pub fn rational_polynomial_integer_pair_gen() -> Generator<(RationalPolynomial, Integer)> {
    Generator::new(
        &exhaustive_rational_polynomial_integer_pair_gen,
        &random_rational_polynomial_integer_pair_gen,
        &special_random_rational_polynomial_integer_pair_gen,
    )
}

pub fn rational_polynomial_integer_vec_pair_gen() -> Generator<(RationalPolynomial, Vec<Integer>)> {
    Generator::new(
        &exhaustive_rational_polynomial_integer_vec_pair_gen,
        &random_rational_polynomial_integer_vec_pair_gen,
        &special_random_rational_polynomial_integer_vec_pair_gen,
    )
}

pub fn rational_polynomial_natural_pair_gen() -> Generator<(RationalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_rational_polynomial_natural_pair_gen,
        &random_rational_polynomial_natural_pair_gen,
        &special_random_rational_polynomial_natural_pair_gen,
    )
}

// All `(RationalPolynomial, Natural)` where the `Natural` is positive.
pub fn rational_polynomial_natural_pair_gen_var_1() -> Generator<(RationalPolynomial, Natural)> {
    Generator::new(
        &exhaustive_rational_polynomial_natural_pair_gen_var_1,
        &random_rational_polynomial_natural_pair_gen_var_1,
        &special_random_rational_polynomial_natural_pair_gen_var_1,
    )
}

// All `(RationalPolynomial, IntegerPolynomial, Natural)` where the `Natural` is positive.
pub fn rational_polynomial_integer_polynomial_natural_triple_gen_var_1()
-> Generator<(RationalPolynomial, IntegerPolynomial, Natural)> {
    Generator::new(
        &exhaustive_rational_polynomial_integer_polynomial_natural_triple_gen_var_1,
        &random_rational_polynomial_integer_polynomial_natural_triple_gen_var_1,
        &special_random_rational_polynomial_integer_polynomial_natural_triple_gen_var_1,
    )
}

pub fn rational_polynomial_unsigned_pair_gen<T: PrimitiveUnsigned>()
-> Generator<(RationalPolynomial, T)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen,
        &random_rational_polynomial_primitive_int_pair_gen,
        &special_random_rational_polynomial_unsigned_pair_gen,
    )
}

pub fn rational_polynomial_signed_pair_gen<T: PrimitiveSigned>()
-> Generator<(RationalPolynomial, T)> {
    Generator::new(
        &exhaustive_rational_polynomial_signed_pair_gen,
        &random_rational_polynomial_primitive_int_pair_gen,
        &special_random_rational_polynomial_signed_pair_gen,
    )
}

// All `(RationalPolynomial, T)` where `T` is small and signed.
pub fn rational_polynomial_signed_pair_gen_var_1<T: PrimitiveSigned>()
-> Generator<(RationalPolynomial, T)> {
    Generator::new(
        &exhaustive_rational_polynomial_signed_pair_gen_var_1,
        &random_rational_polynomial_signed_pair_gen_var_1,
        &special_random_rational_polynomial_signed_pair_gen_var_1,
    )
}

pub fn rational_polynomial_unsigned_pair_gen_var_1() -> Generator<(RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen_var_1,
        &random_rational_polynomial_unsigned_pair_gen_var_1,
        &special_random_rational_polynomial_unsigned_pair_gen_var_1,
    )
}

// All pairs `(p, len)` where the constant coefficient of `p` is nonzero and `len` is at most 19.
pub fn rational_polynomial_unsigned_pair_gen_var_4() -> Generator<(RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen_var_4,
        &random_rational_polynomial_unsigned_pair_gen_var_4,
        &special_random_rational_polynomial_unsigned_pair_gen_var_4,
    )
}

// All `(RationalPolynomial, u64, u64)` where both `u64`s are small and the first is no greater than
// the second.
pub fn rational_polynomial_unsigned_unsigned_triple_gen_var_2()
-> Generator<(RationalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_unsigned_triple_gen_var_2,
        &random_rational_polynomial_unsigned_unsigned_triple_gen_var_2,
        &special_random_rational_polynomial_unsigned_unsigned_triple_gen_var_2,
    )
}

// All `(RationalPolynomial, u64, u64)` where the first `u64` is at most 19 and the second is small.
pub fn rational_polynomial_unsigned_unsigned_triple_gen_var_1()
-> Generator<(RationalPolynomial, u64, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_unsigned_triple_gen_var_1,
        &random_rational_polynomial_unsigned_unsigned_triple_gen_var_1,
        &special_random_rational_polynomial_unsigned_unsigned_triple_gen_var_1,
    )
}

// All `(RationalPolynomial, u64)` where the `u64` is positive and small, and every exponent at
// which the polynomial has a nonzero coefficient is a multiple of the `u64`.
pub fn rational_polynomial_unsigned_pair_gen_var_2() -> Generator<(RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen_var_2,
        &random_rational_polynomial_unsigned_pair_gen_var_2,
        &special_random_rational_polynomial_unsigned_pair_gen_var_2,
    )
}

// All `(RationalPolynomial, T)` where `T` is small and unsigned.
pub fn rational_polynomial_unsigned_pair_gen_var_3<T: PrimitiveUnsigned>()
-> Generator<(RationalPolynomial, T)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen_var_3,
        &random_rational_polynomial_unsigned_pair_gen_var_3,
        &special_random_rational_polynomial_unsigned_pair_gen_var_3,
    )
}

// All `(RationalVector, Vec<u64>)` where every `u64` in the `Vec` is less than the vector's
// dimension: a vector and a selection of its coordinates.
pub fn rational_vector_unsigned_vec_pair_gen_var_1() -> Generator<(RationalVector, Vec<u64>)> {
    Generator::new_no_special(
        &exhaustive_rational_vector_unsigned_vec_pair_gen_var_1,
        &random_rational_vector_unsigned_vec_pair_gen_var_1,
    )
}

// All pairs `(p, len)` where the constant coefficient of `p` is 0, its coefficient of $x$ is
// nonzero, and `len` is at most 19.
pub fn rational_polynomial_unsigned_pair_gen_var_5() -> Generator<(RationalPolynomial, u64)> {
    Generator::new(
        &exhaustive_rational_polynomial_unsigned_pair_gen_var_5,
        &random_rational_polynomial_unsigned_pair_gen_var_5,
        &special_random_rational_polynomial_unsigned_pair_gen_var_5,
    )
}

// -- (RationalPolynomial, RationalMatrix) --

// All `(RationalPolynomial, RationalMatrix)` where the matrix is square and of dimension at most 8,
// with small coefficients and elements in the random modes.
pub fn rational_polynomial_rational_matrix_pair_gen_var_1()
-> Generator<(RationalPolynomial, RationalMatrix)> {
    Generator::new(
        &exhaustive_rational_polynomial_rational_matrix_pair_gen_var_1,
        &random_rational_polynomial_rational_matrix_pair_gen_var_1,
        &special_random_rational_polynomial_rational_matrix_pair_gen_var_1,
    )
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::{
    AbsDiff, AbsDiffAssign, CeilingDivAssignNegMod, CeilingDivNegMod, CheckedNextPowerOf2,
    MulShrRound, MulShrRoundAssign, NextPowerOf2, NextPowerOf2Assign, RootAssignRem, RootRem,
    SqrtAssignRem, SqrtRem, UnsignedAbs, XMulYToZZ, XXAddYYToZZ, XXDivModYToQR, XXSubYYToZZ,
    XXXAddYYYToZZZ, XXXSubYYYToZZZ, XXXXAddYYYYToZZZZ,
};
use crate::num::basic::integers::PrimitiveInt;
use crate::num::basic::signeds::PrimitiveSigned;
use crate::num::comparison::traits::OrdDouble;
use crate::num::conversion::traits::{
    Digits, FromOtherTypeSlice, IntegerMantissaAndExponent, PowerOf2DigitIterable, PowerOf2Digits,
    SciMantissaAndExponent, VecFromOtherType, VecFromOtherTypeSlice,
};
use crate::num::exponential::traits::{
    CeilingLogBase, CeilingLogBase2, CeilingLogBasePowerOf2, CheckedLogBase, CheckedLogBase2,
    CheckedLogBasePowerOf2, FloorLogBase, FloorLogBase2, FloorLogBasePowerOf2,
};
use crate::num::factorization::primes::{PrimesIterator, PrimesLessThanIterator};
use crate::num::factorization::traits::{
    CheckedDivisorSigma, CheckedNextPrime, CheckedNextProbablePrime, CheckedRamanujanTau,
    CheckedSumOfSquaresCount, DivisorSigma, Divisors, EulerPhi, Factor, IsLucasProbablePrime,
    IsPrime, IsProbablePrime, IsSquarefree, IsStrongProbablePrime, MoebiusMu, NextPrime,
    NextPrimeAssign, NextProbablePrime, NextProbablePrimeAssign, Primes, PrimitiveRootPrime,
    Radical, SquarefreePart, UnorderedDivisors,
};
use crate::num::logic::traits::{BitBlockAccess, HammingDistance};
use crate::num::modular::traits::{
    BalancedMod, BalancedModPowerOf2, Crt, ModAbsSquared, ModAbsSquaredAssign, ModAdd,
    ModAddAssign, ModAddMul, ModAddMulAssign, ModAddMulShl, ModAddMulShlAssign, ModDiscreteLog,
    ModDiscreteLogPrecomputed, ModDiv, ModInverse, ModIsReduced, ModMul, ModMulAssign,
    ModMulPrecomputed, ModMulPrecomputedAssign, ModNeg, ModNegAssign, ModPow, ModPowAssign,
    ModPowPrecomputed, ModPowPrecomputedAssign, ModPowerOf2, ModPowerOf2AbsSquared,
    ModPowerOf2AbsSquaredAssign, ModPowerOf2Add, ModPowerOf2AddAssign, ModPowerOf2AddMul,
    ModPowerOf2AddMulAssign, ModPowerOf2AddMulShl, ModPowerOf2AddMulShlAssign, ModPowerOf2Div,
    ModPowerOf2Inverse, ModPowerOf2IsReduced, ModPowerOf2Mul, ModPowerOf2MulAssign, ModPowerOf2Neg,
    ModPowerOf2NegAssign, ModPowerOf2Pow, ModPowerOf2PowAssign, ModPowerOf2Product, ModPowerOf2Shl,
    ModPowerOf2ShlAssign, ModPowerOf2Shr, ModPowerOf2ShrAssign, ModPowerOf2Sqrt, ModPowerOf2Square,
    ModPowerOf2SquareAssign, ModPowerOf2Sub, ModPowerOf2SubAssign, ModPowerOf2SubMul,
    ModPowerOf2SubMulAssign, ModPowerOf2SubMulShl, ModPowerOf2SubMulShlAssign, ModPowerOf2Sum,
    ModProduct, ModShl, ModShlAssign, ModShr, ModShrAssign, ModSqrt, ModSquare, ModSquareAssign,
    ModSquarePrecomputed, ModSquarePrecomputedAssign, ModSub, ModSubAssign, ModSubMul,
    ModSubMulAssign, ModSubMulShl, ModSubMulShlAssign, ModSum, NegMod, NegModAssign,
    NegModPowerOf2, NegModPowerOf2Assign,
};
use crate::num::number_theory::traits::{
    BellNumber, CheckedBellNumber, CheckedDoubleFactorial, CheckedFactorial,
    CheckedFallingFactorial, CheckedFibonacci, CheckedLcm, CheckedLucasNumber,
    CheckedMultifactorial, CheckedPrimorial, CheckedRisingFactorial,
    CheckedStirlingNumberOfTheSecondKind, CheckedSubfactorial,
    CheckedUnsignedStirlingNumberOfTheFirstKind, CoprimeWith, DoubleFactorial, ExtendedGcd,
    Factorial, FallingFactorial, Fibonacci, Gcd, GcdAssign, Lcm, LcmAssign, LucasNumber,
    Multifactorial, Primorial, RisingFactorial, StirlingNumberOfTheSecondKind, Subfactorial,
    UnsignedStirlingNumberOfTheFirstKind,
};

/// Defines functions on primitive unsigned integer types: uxx and usize.
pub trait PrimitiveUnsigned:
    AbsDiff<Self, Output = Self>
    + AbsDiffAssign<Self>
    + BalancedMod<Self, Output: PrimitiveSigned + UnsignedAbs<Output = Self>>
    + BalancedModPowerOf2<Output: PrimitiveSigned + UnsignedAbs<Output = Self>>
    + BitBlockAccess<Bits = Self>
    + CeilingLogBase<Output = u64>
    + CeilingLogBase2<Output = u64>
    + CeilingLogBasePowerOf2<u64, Output = u64>
    + CeilingDivAssignNegMod<Self, ModOutput = Self>
    + CeilingDivNegMod<Self, DivOutput = Self, ModOutput = Self>
    + CheckedDivisorSigma<Output = Self>
    + CheckedDoubleFactorial
    + BellNumber
    + CheckedBellNumber
    + CheckedFactorial
    + CheckedFallingFactorial
    + CheckedFibonacci
    + CheckedMultifactorial
    + CheckedLucasNumber
    + CheckedPrimorial
    + CheckedRamanujanTau
    + CheckedRisingFactorial
    + CheckedStirlingNumberOfTheSecondKind
    + CheckedSubfactorial
    + CheckedSumOfSquaresCount<Output = Self>
    + CheckedUnsignedStirlingNumberOfTheFirstKind
    + CheckedLcm<Self, Output = Self>
    + CheckedLogBase<Output = u64>
    + CheckedLogBase2<Output = u64>
    + CheckedLogBasePowerOf2<u64, Output = u64>
    + CheckedNextPowerOf2<Output = Self>
    + CheckedNextPrime<Output = Self>
    + CheckedNextProbablePrime<Output = Self>
    + CoprimeWith<Self>
    + Crt<Output = Self>
    + DivisorSigma<Output = Self>
    + Divisors
    + DoubleFactorial
    + Digits<u8>
    + Digits<u16>
    + Digits<u32>
    + Digits<u64>
    + Digits<u128>
    + Digits<usize>
    + EulerPhi<Output = Self>
    + ExtendedGcd<Self, Gcd = Self>
    + Factor<FACTORS: IntoIterator<Item = (Self, u8)>>
    + Factorial
    + FallingFactorial<Output = Self>
    + Fibonacci
    + FloorLogBase<Output = u64>
    + FloorLogBase2<Output = u64>
    + FloorLogBasePowerOf2<u64, Output = u64>
    + From<u8>
    + FromOtherTypeSlice<u8>
    + FromOtherTypeSlice<u16>
    + FromOtherTypeSlice<u32>
    + FromOtherTypeSlice<u64>
    + FromOtherTypeSlice<u128>
    + FromOtherTypeSlice<usize>
    + Gcd<Self, Output = Self>
    + GcdAssign<Self>
    + HammingDistance
    + IntegerMantissaAndExponent<Self, u64>
    + IsLucasProbablePrime
    + IsPrime
    + IsProbablePrime
    + IsSquarefree
    + IsStrongProbablePrime
    + Lcm<Self, Output = Self>
    + LcmAssign<Self>
    + LucasNumber
    + ModIsReduced<Self>
    + ModAdd<Self, Self, Output = Self>
    + ModAddAssign<Self, Self>
    + ModDiscreteLog<Self, Self, Output = Self>
    + ModDiscreteLogPrecomputed<Self, Self, Output = Self>
    + ModDiv<Self, Self, Output = Self>
    + ModInverse<Self, Output = Self>
    + ModMul<Self, Self, Output = Self>
    + ModMulAssign<Self, Self>
    + ModAddMul<Self, Self, Self, Output = Self>
    + ModAddMulAssign<Self, Self, Self>
    + ModShl<i8, Self, Output = Self>
    + ModShl<i16, Self, Output = Self>
    + ModShl<i32, Self, Output = Self>
    + ModShl<i64, Self, Output = Self>
    + ModShl<i128, Self, Output = Self>
    + ModShl<u8, Self, Output = Self>
    + ModShl<u16, Self, Output = Self>
    + ModShl<u32, Self, Output = Self>
    + ModShl<u64, Self, Output = Self>
    + ModShl<u128, Self, Output = Self>
    + ModShlAssign<i8, Self>
    + ModShlAssign<i16, Self>
    + ModShlAssign<i32, Self>
    + ModShlAssign<i64, Self>
    + ModShlAssign<i128, Self>
    + ModShlAssign<u8, Self>
    + ModShlAssign<u16, Self>
    + ModShlAssign<u32, Self>
    + ModShlAssign<u64, Self>
    + ModShlAssign<u128, Self>
    + ModShr<i8, Self, Output = Self>
    + ModShr<i16, Self, Output = Self>
    + ModShr<i32, Self, Output = Self>
    + ModShr<i64, Self, Output = Self>
    + ModShr<i128, Self, Output = Self>
    + ModShrAssign<i8, Self>
    + ModShrAssign<i16, Self>
    + ModShrAssign<i32, Self>
    + ModShrAssign<i64, Self>
    + ModShrAssign<i128, Self>
    + ModSqrt<Self, Output = Self>
    + ModSubMul<Self, Self, Self, Output = Self>
    + ModSubMulAssign<Self, Self, Self>
    + ModAddMulShl<Self, Self, Self, Output = Self>
    + ModAddMulShlAssign<Self, Self, Self>
    + ModSubMulShl<Self, Self, Self, Output = Self>
    + ModSubMulShlAssign<Self, Self, Self>
    + ModSum<Self, Self>
    + MoebiusMu
    + MulShrRound<Self, i8, Output = Self>
    + MulShrRound<Self, i16, Output = Self>
    + MulShrRound<Self, i32, Output = Self>
    + MulShrRound<Self, i64, Output = Self>
    + MulShrRound<Self, i128, Output = Self>
    + MulShrRound<Self, u8, Output = Self>
    + MulShrRound<Self, u16, Output = Self>
    + MulShrRound<Self, u32, Output = Self>
    + MulShrRound<Self, u64, Output = Self>
    + MulShrRound<Self, u128, Output = Self>
    + MulShrRoundAssign<Self, i8>
    + MulShrRoundAssign<Self, i16>
    + MulShrRoundAssign<Self, i32>
    + MulShrRoundAssign<Self, i64>
    + MulShrRoundAssign<Self, i128>
    + MulShrRoundAssign<Self, u8>
    + MulShrRoundAssign<Self, u16>
    + MulShrRoundAssign<Self, u32>
    + MulShrRoundAssign<Self, u64>
    + MulShrRoundAssign<Self, u128>
    + Radical<Output = Self>
    + RisingFactorial<Output = Self>
    + SquarefreePart<Output = Self>
    + UnorderedDivisors
    + for<'a> ModSum<&'a Self, Self>
    + ModProduct<Self, Self>
    + for<'a> ModProduct<&'a Self, Self>
    + ModMulPrecomputed<Self, Self, Output = Self>
    + ModMulPrecomputedAssign<Self, Self>
    + ModNeg<Self, Output = Self>
    + ModNegAssign<Self>
    + ModPow<u64, Self, Output = Self>
    + ModPowAssign<u64, Self>
    + ModPowerOf2<Output = Self>
    + ModPowerOf2Add<Self, Output = Self>
    + ModPowerOf2AddAssign<Self>
    + ModPowerOf2Div<Self, Output = Self>
    + ModPowerOf2Inverse<Output = Self>
    + ModPowerOf2IsReduced
    + ModPowerOf2Mul<Self, Output = Self>
    + ModPowerOf2MulAssign<Self>
    + ModPowerOf2AddMul<Self, Self, Output = Self>
    + ModPowerOf2AddMulAssign<Self, Self>
    + ModPowerOf2SubMul<Self, Self, Output = Self>
    + ModPowerOf2SubMulAssign<Self, Self>
    + ModPowerOf2AddMulShl<Self, Self, Output = Self>
    + ModPowerOf2AddMulShlAssign<Self, Self>
    + ModPowerOf2SubMulShl<Self, Self, Output = Self>
    + ModPowerOf2SubMulShlAssign<Self, Self>
    + ModPowerOf2Sum
    + for<'a> ModPowerOf2Sum<&'a Self>
    + ModPowerOf2Product
    + for<'a> ModPowerOf2Product<&'a Self>
    + ModPowerOf2Neg<Output = Self>
    + ModPowerOf2NegAssign
    + ModPowerOf2Pow<u64, Output = Self>
    + ModPowerOf2PowAssign<u64>
    + ModPowerOf2Shl<i8, Output = Self>
    + ModPowerOf2Shl<i16, Output = Self>
    + ModPowerOf2Shl<i32, Output = Self>
    + ModPowerOf2Shl<i64, Output = Self>
    + ModPowerOf2Shl<i128, Output = Self>
    + ModPowerOf2Shl<u8, Output = Self>
    + ModPowerOf2Shl<u16, Output = Self>
    + ModPowerOf2Shl<u32, Output = Self>
    + ModPowerOf2Shl<u64, Output = Self>
    + ModPowerOf2Shl<u128, Output = Self>
    + ModPowerOf2ShlAssign<u8>
    + ModPowerOf2ShlAssign<u16>
    + ModPowerOf2ShlAssign<u32>
    + ModPowerOf2ShlAssign<u64>
    + ModPowerOf2ShlAssign<u128>
    + ModPowerOf2ShlAssign<usize>
    + ModPowerOf2ShlAssign<i8>
    + ModPowerOf2ShlAssign<i16>
    + ModPowerOf2ShlAssign<i32>
    + ModPowerOf2ShlAssign<i64>
    + ModPowerOf2ShlAssign<i128>
    + ModPowerOf2ShlAssign<isize>
    + ModPowerOf2Shr<i8, Output = Self>
    + ModPowerOf2Shr<i16, Output = Self>
    + ModPowerOf2Shr<i32, Output = Self>
    + ModPowerOf2Shr<i64, Output = Self>
    + ModPowerOf2Shr<i128, Output = Self>
    + ModPowerOf2ShrAssign<i8>
    + ModPowerOf2ShrAssign<i16>
    + ModPowerOf2ShrAssign<i32>
    + ModPowerOf2ShrAssign<i64>
    + ModPowerOf2ShrAssign<i128>
    + ModPowerOf2ShrAssign<isize>
    + ModPowerOf2Sqrt<Output = Self>
    + ModPowerOf2AbsSquared<Output = Self>
    + ModPowerOf2AbsSquaredAssign
    + ModPowerOf2Square<Output = Self>
    + ModPowerOf2SquareAssign
    + ModPowerOf2Sub<Self, Output = Self>
    + ModPowerOf2SubAssign<Self>
    + ModPowPrecomputed<u64, Self, Output = Self>
    + ModPowPrecomputedAssign<u64, Self>
    + ModAbsSquared<Self, Output = Self>
    + ModAbsSquaredAssign<Self>
    + ModSquare<Self, Output = Self>
    + ModSquareAssign<Self>
    + ModSquarePrecomputed<u64, Self, Output = Self>
    + ModSquarePrecomputedAssign<u64, Self>
    + ModSub<Self, Self, Output = Self>
    + ModSubAssign<Self, Self>
    + Multifactorial
    + NegMod<Self, Output = Self>
    + NegModAssign<Self>
    + NegModPowerOf2<Output = Self>
    + NegModPowerOf2Assign
    + NextPowerOf2<Output = Self>
    + NextPowerOf2Assign
    + NextPrime<Output = Self>
    + NextPrimeAssign
    + NextProbablePrime<Output = Self>
    + NextProbablePrimeAssign
    + OrdDouble<Self>
    + PowerOf2Digits<u8>
    + PowerOf2Digits<u16>
    + PowerOf2Digits<u32>
    + PowerOf2Digits<u64>
    + PowerOf2Digits<u128>
    + PowerOf2Digits<usize>
    + PowerOf2DigitIterable<u8>
    + PowerOf2DigitIterable<u16>
    + PowerOf2DigitIterable<u32>
    + PowerOf2DigitIterable<u64>
    + PowerOf2DigitIterable<u128>
    + PowerOf2DigitIterable<usize>
    + Primes<I = PrimesIterator<Self>, LI = PrimesLessThanIterator<Self>>
    + PrimitiveInt
    + PrimitiveRootPrime<Output = Self>
    + Primorial
    + RootRem<u64, RootOutput = Self, RemOutput = Self>
    + RootAssignRem<u64, RemOutput = Self>
    + SciMantissaAndExponent<f32, u64>
    + SciMantissaAndExponent<f64, u64>
    + SqrtRem<SqrtOutput = Self, RemOutput = Self>
    + SqrtAssignRem<RemOutput = Self>
    + StirlingNumberOfTheSecondKind
    + Subfactorial
    + UnsignedStirlingNumberOfTheFirstKind
    + VecFromOtherType<u8>
    + VecFromOtherType<u16>
    + VecFromOtherType<u32>
    + VecFromOtherType<u64>
    + VecFromOtherType<u128>
    + VecFromOtherType<usize>
    + VecFromOtherTypeSlice<u8>
    + VecFromOtherTypeSlice<u16>
    + VecFromOtherTypeSlice<u32>
    + VecFromOtherTypeSlice<u64>
    + VecFromOtherTypeSlice<u128>
    + VecFromOtherTypeSlice<usize>
    + XXAddYYToZZ
    + XXDivModYToQR
    + XXSubYYToZZ
    + XMulYToZZ
    + XXXAddYYYToZZZ
    + XXXSubYYYToZZZ
    + XXXXAddYYYYToZZZZ
{
}

macro_rules! impl_basic_traits {
    ($u:ident) => {
        impl PrimitiveUnsigned for $u {}
    };
}
apply_to_unsigneds!(impl_basic_traits);

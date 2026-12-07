// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::{
    ComparableGaussianRational, ComparableGaussianRationalRef, GaussianRational,
};
use core::fmt::{Debug, Display, Formatter, Result, Write};

// Writes the imaginary term of a nonzero imaginary part, without its sign: the absolute value of
// the numerator directly followed by 'i', then the denominator if it is not 1. Numerators of 1 are
// elided, so 1/2 is written "i/2" and 1 is written "i".
fn fmt_unsigned_imaginary_term(q: &Rational, f: &mut Formatter) -> Result {
    let n = q.numerator_ref();
    let d = q.denominator_ref();
    if *n != 1u32 {
        Display::fmt(n, f)?;
    }
    f.write_char('i')?;
    if *d != 1u32 {
        f.write_char('/')?;
        Display::fmt(d, f)?;
    }
    Ok(())
}

impl Display for GaussianRational {
    /// Converts a [`GaussianRational`] to a [`String`].
    ///
    /// A value with a zero imaginary part is written as its real part alone; in particular, zero is
    /// `"0"`. An imaginary term is written as the absolute value of its numerator, directly
    /// followed by `'i'`, then a `'/'` and the denominator if the denominator is not 1; numerators
    /// of 1 are elided. So 1/2 times i is written `"i/2"`, and 5/6 times i is `"5i/6"`. A purely
    /// imaginary value carries its own sign, and otherwise the real term is written first and the
    /// imaginary term follows with a joining sign, as in `"2/3-5i/6"`.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::conversion::traits::ImaginaryFrom;
    /// use malachite_q::Rational;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(GaussianRational::default().to_string(), "0");
    /// assert_eq!(
    ///     GaussianRational::from(Rational::from_signeds(-2, 3)).to_string(),
    ///     "-2/3"
    /// );
    /// assert_eq!(GaussianRational::imaginary_from(1).to_string(), "i");
    /// assert_eq!(
    ///     GaussianRational::imaginary_from(Rational::from_signeds(1, 2)).to_string(),
    ///     "i/2"
    /// );
    /// assert_eq!(
    ///     GaussianRational::imaginary_from(Rational::from_signeds(-5, 6)).to_string(),
    ///     "-5i/6"
    /// );
    ///
    /// let g = GaussianRational::from_real_and_imaginary(
    ///     Rational::from_signeds(2, 3),
    ///     Rational::from_signeds(-5, 6),
    /// );
    /// assert_eq!(g.to_string(), "2/3-5i/6");
    /// let g = GaussianRational::from_real_and_imaginary(
    ///     Rational::from(1),
    ///     Rational::from_signeds(-1, 2),
    /// );
    /// assert_eq!(g.to_string(), "1-i/2");
    /// ```
    fn fmt(&self, f: &mut Formatter) -> Result {
        if self.numerator.imaginary == 0u32 {
            return Display::fmt(&self.real(), f);
        }
        if self.numerator.real != 0u32 {
            Display::fmt(&self.real(), f)?;
            if self.imaginary() > 0u32 {
                f.write_char('+')?;
            } else {
                f.write_char('-')?;
            }
        } else if self.imaginary() < 0u32 {
            f.write_char('-')?;
        }
        fmt_unsigned_imaginary_term(&self.imaginary(), f)
    }
}

impl Debug for GaussianRational {
    /// Converts a [`GaussianRational`] to a [`String`].
    ///
    /// This is the same as the [`Display::fmt`] implementation, so that a collection of
    /// [`GaussianRational`]s is written the same way its elements are displayed.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::strings::ToDebugString;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let xs = vec![
    ///     GaussianRational::from_str("1/2-3i/4").unwrap(),
    ///     GaussianRational::from_str("i").unwrap(),
    ///     GaussianRational::from_str("-5").unwrap(),
    /// ];
    /// assert_eq!(xs[0].to_debug_string(), "1/2-3i/4");
    /// assert_eq!(xs[1].to_debug_string(), "i");
    /// assert_eq!(xs[2].to_debug_string(), "-5");
    /// assert_eq!(xs.to_debug_string(), "[1/2-3i/4, i, -5]");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(self, f)
    }
}

impl Display for ComparableGaussianRational {
    /// Converts a [`ComparableGaussianRational`] to a [`String`], writing the wrapped
    /// [`GaussianRational`] exactly as its own [`Display`] implementation does.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_q::gaussian_rational::{ComparableGaussianRational, GaussianRational};
    ///
    /// assert_eq!(
    ///     ComparableGaussianRational(GaussianRational::I).to_string(),
    ///     "i"
    /// );
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(&self.0, f)
    }
}

impl Display for ComparableGaussianRationalRef<'_> {
    /// Converts a [`ComparableGaussianRationalRef`] to a [`String`], writing the wrapped
    /// [`GaussianRational`] exactly as its own [`Display`] implementation does.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_q::gaussian_rational::{ComparableGaussianRationalRef, GaussianRational};
    ///
    /// let x = GaussianRational::I;
    /// assert_eq!(ComparableGaussianRationalRef(&x).to_string(), "i");
    /// ```
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Display::fmt(self.0, f)
    }
}

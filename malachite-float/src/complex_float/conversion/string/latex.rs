// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::conversion::string::to_string::{
    float_kind, write_complex, write_math_imaginary,
};
use crate::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat};
use core::fmt::{Formatter, Result};
use malachite_base::strings::latex::ToLatex;

impl ToLatex for ComplexFloat {
    /// Writes a [`ComplexFloat`] as a LaTeX math-mode fragment.
    ///
    /// The parts are written as [`Float`](crate::Float)s are, and arranged as
    /// [`Display`](core::fmt::Display) arranges them: a part that is a positive zero is left out,
    /// unless both are, and the imaginary part is followed by `i`. If the imaginary part is
    /// infinite, there is a space before the `i`; if it is NaN, there is a thin space, `\,`; and if
    /// it is written with a power of 10, it is in parentheses.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts
    /// of the value.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowerOf2;
    /// use malachite_base::num::basic::traits::{I, NaN, Zero};
    /// use malachite_base::num::conversion::traits::ImaginaryFrom;
    /// use malachite_base::strings::latex::ToLatex;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let z = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_latex_string(), "1.5-2.0i");
    /// assert_eq!(ComplexFloat::ZERO.to_latex_string(), "0.0");
    /// assert_eq!(ComplexFloat::I.to_latex_string(), "1.0i");
    /// assert_eq!(
    ///     ComplexFloat::NAN.to_latex_string(),
    ///     r"\text{NaN}+\text{NaN}\,i"
    /// );
    ///
    /// let x = Float::power_of_2(100u64);
    /// assert_eq!(
    ///     ComplexFloat::imaginary_from(x).to_latex_string(),
    ///     r"(1.3 \times 10^{30})i"
    /// );
    /// ```
    #[inline]
    fn fmt_latex(&self, f: &mut Formatter) -> Result {
        write_complex(
            f,
            &float_kind(&self.real),
            &float_kind(&self.imaginary),
            "i",
            if self.imaginary.is_nan() {
                r"\,i"
            } else {
                " i"
            },
            |f| self.real.fmt_latex(f),
            |f| write_math_imaginary(f, &self.imaginary.to_latex_string()),
        )
    }
}

impl ToLatex for ComparableComplexFloat {
    /// Writes a [`ComparableComplexFloat`] as a LaTeX math-mode fragment.
    ///
    /// The fragment is the wrapped [`ComplexFloat`]'s own: the wrapper changes how values are
    /// compared, but not what the value is.
    ///
    /// # Worst-case complexity
    /// Same as the time and additional memory complexity of `fmt_latex` for [`ComplexFloat`].
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_base::strings::latex::ToLatex;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// assert_eq!(
    ///     ComparableComplexFloat(ComplexFloat::I).to_latex_string(),
    ///     "1.0i"
    /// );
    /// ```
    #[inline]
    fn fmt_latex(&self, f: &mut Formatter) -> Result {
        self.0.fmt_latex(f)
    }
}

impl ToLatex for ComparableComplexFloatRef<'_> {
    /// Writes a [`ComparableComplexFloatRef`] as a LaTeX math-mode fragment.
    ///
    /// The fragment is the wrapped [`ComplexFloat`]'s own: the wrapper changes how values are
    /// compared, but not what the value is.
    ///
    /// # Worst-case complexity
    /// Same as the time and additional memory complexity of `fmt_latex` for [`ComplexFloat`].
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_base::strings::latex::ToLatex;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// assert_eq!(
    ///     ComparableComplexFloatRef(&ComplexFloat::I).to_latex_string(),
    ///     "1.0i"
    /// );
    /// ```
    #[inline]
    fn fmt_latex(&self, f: &mut Formatter) -> Result {
        self.0.fmt_latex(f)
    }
}

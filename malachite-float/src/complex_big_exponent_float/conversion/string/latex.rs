// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::conversion::string::to_string::big_exponent_float_kind;
use crate::complex_float::conversion::string::to_string::{write_complex, write_math_imaginary};
use core::fmt::{Formatter, Result};
use malachite_base::strings::latex::ToLatex;

impl ToLatex for ComplexBigExponentFloat {
    /// Writes a [`ComplexBigExponentFloat`] as a LaTeX math-mode fragment.
    ///
    /// The parts are written as [`BigExponentFloat`](crate::BigExponentFloat)s are, and arranged as
    /// [`Display`](core::fmt::Display) arranges them: a part that is zero is left out, unless both
    /// are, and the imaginary part is followed by `i`. If the imaginary part is infinite, there is
    /// a space before the `i`; if it is NaN, there is a thin space, `\,`; and if it is written with
    /// a power of 10, it is in parentheses.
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
    /// use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
    ///
    /// let z = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// assert_eq!(z.to_latex_string(), "1.5-2.0i");
    /// assert_eq!(ComplexBigExponentFloat::ZERO.to_latex_string(), "0.0");
    /// assert_eq!(ComplexBigExponentFloat::I.to_latex_string(), "1.0i");
    /// assert_eq!(
    ///     ComplexBigExponentFloat::NAN.to_latex_string(),
    ///     r"\text{NaN}+\text{NaN}\,i"
    /// );
    ///
    /// let x = BigExponentFloat::power_of_2(100u64);
    /// assert_eq!(
    ///     ComplexBigExponentFloat::imaginary_from(x).to_latex_string(),
    ///     r"(1.3 \times 10^{30})i"
    /// );
    /// ```
    #[inline]
    fn fmt_latex(&self, f: &mut Formatter) -> Result {
        write_complex(
            f,
            &big_exponent_float_kind(&self.real),
            &big_exponent_float_kind(&self.imaginary),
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

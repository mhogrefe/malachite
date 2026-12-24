// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::strings::latex::ToLatex;
use malachite_float::ComplexBigExponentFloat;

#[test]
fn test_to_latex() {
    let test = |s, out| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(z.to_latex_string(), out);
    };
    test("0.0", "0.0");
    test("1.5", "1.5");
    test("-2.0i", "-2.0i");
    test("1.5-2.0i", "1.5-2.0i");
    test("1.5+2.0i", "1.5+2.0i");
    test(
        "1.3e30-7.9e-31i",
        r"1.31 \times 10^{30}-(7.9 \times 10^{-31})i",
    );
    test("NaN", r"\text{NaN}");
    test("1.5+NaN*i", r"1.5+\text{NaN}\,i");
    test("Infinity-Infinity*i", r"\infty-\infty i");
    test("-Infinity*i", r"-\infty i");
    // - an exponent directly followed by the imaginary unit
    test("1.0e100i", r"(9.979 \times 10^{99})i");
    test("-1.0e100i", r"-(9.979 \times 10^{99})i");
    test("1.5+1.0e100i", r"1.5+(9.979 \times 10^{99})i");
    test(
        "1.0e100-1.0e-100i",
        r"9.979 \times 10^{99}-(1.0 \times 10^{-100})i",
    );
}

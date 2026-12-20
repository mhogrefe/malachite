// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::strings::ToUpperExpString;

#[test]
pub fn test_to_upper_exp_string() {
    assert_eq!(0u32.to_upper_exp_string(), "0E0");
    assert_eq!(1234u32.to_upper_exp_string(), "1.234E3");
    assert_eq!((-1200i32).to_upper_exp_string(), "-1.2E3");
    assert_eq!(0.015f64.to_upper_exp_string(), "1.5E-2");
    assert_eq!(f32::INFINITY.to_upper_exp_string(), "inf");
}

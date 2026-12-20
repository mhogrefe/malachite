// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::strings::ToLowerExpString;

#[test]
pub fn test_to_lower_exp_string() {
    assert_eq!(0u32.to_lower_exp_string(), "0e0");
    assert_eq!(1234u32.to_lower_exp_string(), "1.234e3");
    assert_eq!((-1200i32).to_lower_exp_string(), "-1.2e3");
    assert_eq!(0.015f64.to_lower_exp_string(), "1.5e-2");
    assert_eq!(f32::INFINITY.to_lower_exp_string(), "inf");
}

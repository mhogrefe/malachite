// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::arithmetic::square::limbs_square_to_out_basecase;
use crate::platform::Limb;

// `limbs_square_to_out_basecase` once rejected inputs longer than `SQR_TOOM2_THRESHOLD`, and this
// was the version without that limit. Now they are the same.
pub fn limbs_square_to_out_basecase_unrestricted(out: &mut [Limb], xs: &[Limb]) {
    limbs_square_to_out_basecase(out, xs);
}

// The squaring-dispatch thresholds, for building scratch-canary size sweeps (see
// `test_util::scratch`). The threshold constants are `pub(crate)`, so integration tests get the
// list through this function.
pub fn square_dispatch_thresholds() -> Vec<usize> {
    vec![
        crate::platform::SQR_BASECASE_THRESHOLD,
        crate::platform::SQR_TOOM2_THRESHOLD,
        crate::platform::SQR_TOOM3_THRESHOLD,
        crate::platform::SQR_TOOM4_THRESHOLD,
        crate::platform::SQR_TOOM6_THRESHOLD,
        crate::platform::SQR_TOOM8_THRESHOLD,
        crate::natural::arithmetic::square::SQR_FFT_THRESHOLD,
    ]
}

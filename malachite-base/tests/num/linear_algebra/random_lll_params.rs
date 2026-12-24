// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::random::random_lll_params;
use malachite_base::random::{EXAMPLE_SEED, Seed};

#[test]
fn test_random_lll_params() {
    let params = random_lll_params(EXAMPLE_SEED)
        .take(20)
        .map(|p| (p.delta(), p.eta()))
        .collect_vec();
    assert_eq!(
        params,
        &[
            (0.525743686171593, 0.6839120108833484),
            (0.8620340189543508, 0.8930274523785874),
            (0.36143080293288854, 0.5554185551683473),
            (0.8140216738386671, 0.5647832682613817),
            (0.48659294068897596, 0.5886536799566603),
            (0.9273638731443363, 0.6661094983792137),
            (0.8918388292286344, 0.9146089685000808),
            (0.5587417811051812, 0.673375273849296),
            (0.7819625628801203, 0.7530670423330114),
            (0.6189016941401165, 0.7503973325939232),
            (0.967851859104069, 0.7835901168486495),
            (0.7842906779578657, 0.6985657460595872),
            (0.9570574186565955, 0.9562157286309049),
            (0.8154653986889, 0.7558665382213293),
            (0.4893970148874507, 0.5351850738589911),
            (0.44977166631108645, 0.5926241655084856),
            (0.31082667369275474, 0.529366078551975),
            (0.500350713091042, 0.6594693365863757),
            (0.42582588661939236, 0.5713451000787232),
            (0.6297249293266237, 0.6462467194490562),
        ]
    );

    // The numbers of samples with delta in the lowest quarter of its range, with delta in the lower
    // half, and with eta in the lower half of its range, which depends on delta.
    let mut delta_quarter = 0;
    let mut delta_half = 0;
    let mut eta_half = 0;
    for p in random_lll_params(EXAMPLE_SEED).take(10_000) {
        delta_quarter += u32::from(p.delta() < 0.4375);
        delta_half += u32::from(p.delta() < 0.625);
        eta_half += u32::from(p.eta() < 0.25 + p.delta().sqrt() / 2.0);
    }
    assert_eq!((delta_quarter, delta_half, eta_half), (2437, 4997, 4995));
}

#[test]
fn random_lll_params_properties() {
    for i in 0..10u8 {
        let seed = Seed::from_bytes([i; 32]);
        for p in random_lll_params(seed).take(1000) {
            // `new` panics if the parameters are invalid.
            assert_eq!(LllParams::new(p.delta(), p.eta()), p);
        }
    }
}

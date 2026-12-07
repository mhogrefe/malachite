// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{ModPowerOf2Mul, ModPowerOf2Pow};
use malachite_nz::natural::Natural;
use malachite_nz::natural::modular::mod_power_of_2_root_inverse::limbs_root_inverse_mod_power_of_2;
use malachite_nz::platform::Limb;
use malachite_nz::test_util::generators::unsigned_vec_unsigned_pair_gen_var_35;

fn verify_limbs_root_inverse_mod_power_of_2(ys: &[Limb], k: Limb, rs: &[Limb]) {
    let bits = u64::exact_from(rs.len()) << Limb::LOG_WIDTH;
    let r = Natural::from_limbs_asc(rs);
    let y = Natural::from_limbs_asc(&ys[..rs.len()]);
    assert_eq!(
        r.mod_power_of_2_pow(Natural::from(k), bits)
            .mod_power_of_2_mul(y, bits),
        1u32
    );
}

#[test]
fn test_limbs_root_inverse_mod_power_of_2() {
    let test = |ys: &[Limb], k: Limb, out: &[Limb]| {
        let bn = ys.len();
        let mut rs = vec![0; bn];
        let mut scratch = vec![0; 5 * bn];
        limbs_root_inverse_mod_power_of_2(&mut rs, ys, bn, k, &mut scratch);
        assert_eq!(rs, out);
        verify_limbs_root_inverse_mod_power_of_2(ys, k, &rs);
    };
    #[cfg(feature = "32_bit_limbs")]
    {
        // - bn == 1 in limbs_root_inverse_mod_power_of_2
        test(&[1], 3, &[1]);
        test(&[3], 3, &[86656435]);
        test(&[3], 5, &[604577627]);
        test(&[7], 5, &[3346361559]);
        test(&[123], 101, &[199691843]);
        // - bn <= pbn in limbs_root_inverse_mod_power_of_2
        test(&[1, 0], 3, &[1, 0]);
        // - bn > pbn && borrow in limbs_root_inverse_mod_power_of_2
        test(&[1, 0, 1, 0], 3, &[1, 0, 1431655765, 1431655765]);
        // - bn > pbn && !borrow in limbs_root_inverse_mod_power_of_2
        test(&[1, 0, 0, 0], 3, &[1, 0, 0, 0]);
        test(&[3, 0], 3, &[86656435, 2549004545]);
        test(&[5, 7], 3, &[100464117, 896880690]);
        test(&[123, 456, 789], 5, &[2577274563, 355501283, 2959676032]);
        test(
            &[1, 2, 3, 4, 5],
            7,
            &[1, 2454267026, 2717224207, 500870821, 2606317097],
        );
        // - Hensel ladder of at least 4 steps in limbs_root_inverse_mod_power_of_2
        test(
            &[9, 8, 7, 6, 5, 4, 3, 2, 1],
            11,
            &[
                1048644713, 1728479097, 90808976, 3981517408, 1116487364, 2432424463, 3367823807,
                1807771331, 229851696,
            ],
        );
        test(&[3, 0], 4294967293, &[3475108219, 237370281]);
    }
    #[cfg(not(feature = "32_bit_limbs"))]
    {
        // - bn == 1 in limbs_root_inverse_mod_power_of_2
        test(&[1], 3, &[1]);
        test(&[3], 3, &[10947891158217016755]);
        test(&[3], 5, &[11408061509675851611]);
        test(&[7], 5, &[12262311562491292887]);
        test(&[123], 101, &[4468939705347935811]);
        // - bn <= pbn in limbs_root_inverse_mod_power_of_2
        test(&[1, 0], 3, &[1, 0]);
        // - bn > pbn && borrow in limbs_root_inverse_mod_power_of_2
        test(
            &[1, 0, 1, 0],
            3,
            &[1, 0, 6148914691236517205, 6148914691236517205],
        );
        // - bn > pbn && !borrow in limbs_root_inverse_mod_power_of_2
        test(&[1, 0, 0, 0], 3, &[1, 0, 0, 0]);
        test(&[3, 0], 3, &[10947891158217016755, 13743721773613627444]);
        test(&[5, 7], 3, &[11432132906785240565, 2168537227919565333]);
        test(
            &[123, 456, 789],
            5,
            &[196038300129957571, 453107813829296571, 2695093775711877805],
        );
        test(
            &[1, 2, 3, 4, 5],
            7,
            &[
                1,
                2635249153387078802,
                2258784988617496116,
                14843444210914974478,
                14751248905257117493,
            ],
        );
        // - Hensel ladder of at least 4 steps in limbs_root_inverse_mod_power_of_2
        test(
            &[9, 8, 7, 6, 5, 4, 3, 2, 1],
            11,
            &[
                13750296228204186729,
                3637680738885177285,
                12285848613816779301,
                14366221189815595611,
                486391428092523798,
                14962035592121044857,
                8127054279225902636,
                8613124766618470051,
                17118040247545161919,
            ],
        );
        test(
            &[3, 0],
            18446744073709551613,
            &[12826195997845746043, 1349826195600107364],
        );
    }
}

#[test]
#[should_panic]
fn limbs_root_inverse_mod_power_of_2_fail_1() {
    limbs_root_inverse_mod_power_of_2(&mut [0; 1], &[3], 0, 3, &mut [0; 5]);
}

#[test]
#[should_panic]
fn limbs_root_inverse_mod_power_of_2_fail_2() {
    limbs_root_inverse_mod_power_of_2(&mut [0; 1], &[3], 1, 4, &mut [0; 5]);
}

#[test]
fn limbs_root_inverse_mod_power_of_2_properties() {
    unsigned_vec_unsigned_pair_gen_var_35().test_properties(|(ys, k)| {
        let bn = ys.len();
        let mut rs = vec![0; bn];
        let mut scratch = vec![0; 5 * bn];
        limbs_root_inverse_mod_power_of_2(&mut rs, &ys, bn, k, &mut scratch);
        verify_limbs_root_inverse_mod_power_of_2(&ys, k, &rs);
    });
}

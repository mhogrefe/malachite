// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::test_util::generators::unsigned_vec_gen_var_1;
use malachite_nz::natural::Natural;
use malachite_nz::natural::arithmetic::div_exact::limbs_modular_invert_limb;
use malachite_nz::natural::factorization::trial_divide::limbs_trial_divide;
use malachite_nz::platform::Limb;

// The odd primes of the trial-division table, which are the odd primes less than or equal to 7949
// for 64-bit limbs and to 7963 for 32-bit limbs.
fn trial_division_primes() -> Vec<Limb> {
    let largest = if Limb::WIDTH == u64::WIDTH {
        7949
    } else {
        7963
    };
    Limb::primes()
        .skip(1)
        .take_while(|&p| p <= largest)
        .collect()
}

fn verify_limbs_trial_divide(xs: &[Limb], nprimes: usize, factor: Limb) {
    let x = Natural::from_limbs_asc(xs);
    let primes = trial_division_primes();
    let first_divisor = primes
        .iter()
        .position(|&p| (&x).divisible_by(Natural::from(p)));
    if factor == 0 {
        if let Some(i) = first_divisor {
            assert!(i >= nprimes);
        }
    } else {
        assert_eq!(
            Some(limbs_modular_invert_limb::<Limb>(factor)),
            first_divisor.map(|i| primes[i])
        );
    }
}

#[test]
fn test_limbs_trial_divide() {
    let test = |xs: &[Limb], nprimes: usize, p: Limb, where_out: usize| {
        let mut where_ = 0;
        let factor = limbs_trial_divide(xs, nprimes, &mut where_);
        let actual_p = if factor == 0 {
            0
        } else {
            limbs_modular_invert_limb::<Limb>(factor)
        };
        assert_eq!(actual_p, p);
        assert_eq!(where_, where_out);
        verify_limbs_trial_divide(xs, nprimes, factor);
    };
    #[cfg(feature = "32_bit_limbs")]
    {
        // - nprimes exhausted in limbs_trial_divide
        test(&[1], 100, 0, 0);
        // - end of table in limbs_trial_divide
        test(&[1], 1500, 0, 0);
        test(&[2], 100, 0, 0);
        // - divisor found in limbs_trial_divide
        test(&[3], 100, 3, 0);
        test(&[5], 100, 5, 0);
        test(&[15], 100, 3, 0);
        test(&[49], 100, 7, 0);
        test(&[11], 1, 11, 0);
        test(&[7949], 100, 0, 0);
        test(&[7949], 1000, 0, 0);
        test(&[7951], 1000, 0, 0);
        test(&[7963], 1000, 0, 0);
        test(&[0, 1], 1000, 0, 0);
        test(&[3, 3], 1000, 3, 0);
        test(&[1, 1], 1000, 641, 32);
    }
    #[cfg(not(feature = "32_bit_limbs"))]
    {
        // - nprimes exhausted in limbs_trial_divide
        test(&[1], 100, 0, 0);
        // - end of table in limbs_trial_divide
        test(&[1], 1500, 0, 0);
        test(&[2], 100, 0, 0);
        // - divisor found in limbs_trial_divide
        test(&[3], 100, 3, 0);
        test(&[5], 100, 5, 0);
        test(&[15], 100, 3, 0);
        test(&[49], 100, 7, 0);
        test(&[11], 1, 11, 0);
        test(&[7949], 100, 0, 0);
        test(&[7949], 1000, 0, 0);
        test(&[7951], 1000, 0, 0);
        test(&[7963], 1000, 0, 0);
        test(&[0, 1], 1000, 0, 0);
        test(&[3, 3], 1000, 3, 0);
        test(&[1, 1], 1000, 0, 0);
    }
}

#[test]
#[should_panic]
fn limbs_trial_divide_fail() {
    limbs_trial_divide(&[], 100, &mut 0);
}

#[test]
fn limbs_trial_divide_properties() {
    unsigned_vec_gen_var_1::<Limb>().test_properties(|xs| {
        for nprimes in [1, 100, 500, 1000] {
            let mut where_ = 0;
            let factor = limbs_trial_divide(&xs, nprimes, &mut where_);
            verify_limbs_trial_divide(&xs, nprimes, factor);
            if factor != 0 {
                // Resuming at the group of the factor finds it again.
                let mut where_2 = where_;
                assert_eq!(limbs_trial_divide(&xs, nprimes, &mut where_2), factor);
                assert_eq!(where_2, where_);
            }
        }
    });
}

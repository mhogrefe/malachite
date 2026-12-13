// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    divisor_sigma::register(runner);
    divisors::register(runner);
    ecpp::register(runner);
    euler_phi::register(runner);
    factor::register(runner);
    factor_ecm::register(runner);
    factor_pollard_brent::register(runner);
    factor_pollard_brent_single::register(runner);
    factor_refine::register(runner);
    factor_smooth::register(runner);
    factor_trial::register(runner);
    factor_trial_range::register(runner);
    inverse_euler_phi::register(runner);
    is_lucas_probable_prime::register(runner);
    is_power::register(runner);
    is_prime::register(runner);
    is_prime_aprcl::register(runner);
    is_prime_n_pm_1::register(runner);
    is_probable_prime::register(runner);
    is_square::register(runner);
    is_squarefree::register(runner);
    is_strong_probable_prime::register(runner);
    moebius_mu::register(runner);
    next_prime::register(runner);
    next_probable_prime::register(runner);
    primes::register(runner);
    qsieve::register(runner);
    radical::register(runner);
    ramanujan_tau::register(runner);
    random_primes::register(runner);
    squarefree_part::register(runner);
    sum_of_squares_count::register(runner);
    trial_divide::register(runner);
}

mod divisor_sigma;
mod divisors;
mod ecpp;
mod euler_phi;
pub(crate) mod factor;
mod factor_ecm;
mod factor_pollard_brent;
mod factor_pollard_brent_single;
mod factor_refine;
mod factor_smooth;
pub(crate) mod factor_trial;
mod factor_trial_range;
mod inverse_euler_phi;
mod is_lucas_probable_prime;
mod is_power;
mod is_prime;
mod is_prime_aprcl;
mod is_prime_n_pm_1;
mod is_probable_prime;
mod is_square;
mod is_squarefree;
mod is_strong_probable_prime;
mod moebius_mu;
mod next_prime;
mod next_probable_prime;
mod primes;
mod qsieve;
mod radical;
mod ramanujan_tau;
mod random_primes;
mod squarefree_part;
mod sum_of_squares_count;
mod trial_divide;

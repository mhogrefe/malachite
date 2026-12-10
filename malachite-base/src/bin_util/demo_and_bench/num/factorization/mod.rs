// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    checked_next_prime::register(runner);
    checked_next_probable_prime::register(runner);
    factor::register(runner);
    factor_ecm::register(runner);
    is_power::register(runner);
    is_lucas_probable_prime::register(runner);
    is_prime::register(runner);
    is_prime_aprcl::register(runner);
    is_prime_n_pm_1::register(runner);
    is_probable_prime::register(runner);
    is_strong_probable_prime::register(runner);
    is_square::register(runner);
    latex::register(runner);
    next_prime::register(runner);
    next_probable_prime::register(runner);
    prime_sieve::register(runner);
    primes::register(runner);
    primitive_root_prime::register(runner);
    qsieve::register(runner);
    remove_power::register(runner);
    typst::register(runner);
}

mod checked_next_prime;
mod checked_next_probable_prime;
mod factor;
mod factor_ecm;
mod is_lucas_probable_prime;
mod is_power;
mod is_prime;
mod is_prime_aprcl;
mod is_prime_n_pm_1;
mod is_probable_prime;
mod is_square;
mod is_strong_probable_prime;
mod latex;
mod next_prime;
mod next_probable_prime;
mod prime_sieve;
mod primes;
mod primitive_root_prime;
mod qsieve;
mod remove_power;
mod typst;

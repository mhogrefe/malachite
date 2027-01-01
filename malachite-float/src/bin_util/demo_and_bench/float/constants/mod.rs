// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    catalans_constant::register(runner);
    cbrt_2::register(runner);
    champernowne_constant::register(runner);
    copeland_erdos_constant::register(runner);
    e::register(runner);
    eulers_constant::register(runner);
    dottie_number::register(runner);
    gamma_one_quarter::register(runner);
    gamma_one_third::register(runner);
    gauss_constant::register(runner);
    gelfond_schneider_constant::register(runner);
    gelfonds_constant::register(runner);
    glaisher_kinkelin_constant::register(runner);
    lemniscate_constant::register(runner);
    liouvilles_constant::register(runner);
    ln_10::register(runner);
    ln_2::register(runner);
    log_10_2::register(runner);
    log_10_e::register(runner);
    log_2_10::register(runner);
    log_2_e::register(runner);
    omega_constant::register(runner);
    one_over_pi::register(runner);
    one_over_sqrt_pi::register(runner);
    one_over_sqrt_tau::register(runner);
    phi::register(runner);
    pi::register(runner);
    pi_over_2::register(runner);
    pi_over_3::register(runner);
    pi_over_4::register(runner);
    pi_over_6::register(runner);
    pi_over_8::register(runner);
    prime_constant::register(runner);
    prouhet_thue_morse_constant::register(runner);
    ramanujans_constant::register(runner);
    sqrt_2::register(runner);
    sqrt_2_over_2::register(runner);
    sqrt_3::register(runner);
    sqrt_3_over_3::register(runner);
    sqrt_5::register(runner);
    sqrt_5_over_5::register(runner);
    sqrt_pi::register(runner);
    tau::register(runner);
    two_over_pi::register(runner);
    two_over_sqrt_pi::register(runner);
}

mod catalans_constant;
mod cbrt_2;
mod champernowne_constant;
mod copeland_erdos_constant;
mod dottie_number;
mod e;
mod eulers_constant;
mod gamma_one_quarter;
mod gamma_one_third;
mod gauss_constant;
mod gelfond_schneider_constant;
mod gelfonds_constant;
mod glaisher_kinkelin_constant;
mod lemniscate_constant;
mod liouvilles_constant;
mod ln_10;
mod ln_2;
mod log_10_2;
mod log_10_e;
mod log_2_10;
mod log_2_e;
mod omega_constant;
mod one_over_pi;
mod one_over_sqrt_pi;
mod one_over_sqrt_tau;
mod phi;
mod pi;
mod pi_over_2;
mod pi_over_3;
mod pi_over_4;
mod pi_over_6;
mod pi_over_8;
mod prime_constant;
mod prouhet_thue_morse_constant;
mod ramanujans_constant;
mod sqrt_2;
mod sqrt_2_over_2;
mod sqrt_3;
mod sqrt_3_over_3;
mod sqrt_5;
mod sqrt_5_over_5;
mod sqrt_pi;
mod tau;
mod two_over_pi;
mod two_over_sqrt_pi;

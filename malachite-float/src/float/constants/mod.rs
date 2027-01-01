// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// A per-thread cache of $\pi$ and $\ln 2$, and
/// [`clear_constant_cache`](super::Float::clear_constant_cache), which frees it.
pub mod cache;
/// Functions for approximating Catalan's constant, $G=\sum_{k=0}^\infty \frac{(-1)^k}{(2k+1)^2}$.
pub mod catalans_constant;
/// Functions for approximating $\sqrt\[3\]{2}$.
pub mod cbrt_2;
/// Functions for approximating the Champernowne constant in a given base.
pub mod champernowne_constant;
/// Functions for approximating the Copeland–Erdős constant in a given base.
pub mod copeland_erdos_constant;
pub mod dottie_number;
/// Functions for approximating $e$, Euler's number.
pub mod e;
/// Functions for approximating Euler's constant (the Euler–Mascheroni constant),
/// $\gamma=\lim_{n\to\infty}\left(\sum_{k=1}^n \frac{1}{k}-\log n\right)$.
pub mod eulers_constant;
/// Functions for approximating $\Gamma(1/4)$.
pub mod gamma_one_quarter;
/// Functions for approximating $\Gamma(1/3)$.
pub mod gamma_one_third;
/// Functions for approximating Gauss's constant, $G=1/\mathrm{AGM}(1,\sqrt{2})$.
pub mod gauss_constant;
/// Functions for approximating the Gelfond–Schneider constant, $2^{\sqrt 2}$.
pub mod gelfond_schneider_constant;
/// Functions for approximating Gelfond's constant, $e^\pi$.
pub mod gelfonds_constant;
/// Functions for approximating the Glaisher–Kinkelin constant, $A=\lim_{n\to\infty}\frac{1^1
/// 2^2\cdots n^n}{n^{n^2/2+n/2+1/12}e^{-n^2/4}}$.
pub mod glaisher_kinkelin_constant;
/// Functions for approximating the lemniscate constant $\varpi=\pi G$, where $G$ is Gauss's
/// constant.
pub mod lemniscate_constant;
/// Functions for approximating Liouville's constant in a given base.
pub mod liouvilles_constant;
/// Functions for approximating $\ln 10$.
pub mod ln_10;
/// Functions for approximating $\ln 2$.
pub mod ln_2;
/// Functions for approximating $\log_{10} 2$.
pub mod log_10_2;
/// Functions for approximating $\log_{10} e$.
pub mod log_10_e;
/// Functions for approximating $\log_2 10$.
pub mod log_2_10;
/// Functions for approximating $\log_2 e$.
pub mod log_2_e;
/// Functions for approximating the omega constant $\Omega$, the real solution of $\Omega e^\Omega =
/// 1$.
pub mod omega_constant;
/// Functions for approximating $1/\pi$.
pub mod one_over_pi;
/// Functions for approximating $1/\sqrt{\pi}$.
pub mod one_over_sqrt_pi;
/// Functions for approximating $1/\sqrt{\tau}=1/\sqrt{2\pi}$.
pub mod one_over_sqrt_tau;
/// Functions for approximating $\varphi$, the golden ratio.
pub mod phi;
/// Functions for approximating $\pi$.
pub mod pi;
/// Functions for approximating $\pi/2$.
pub mod pi_over_2;
/// Functions for approximating $\pi/3$.
pub mod pi_over_3;
/// Functions for approximating $\pi/4$.
pub mod pi_over_4;
/// Functions for approximating $\pi/6$.
pub mod pi_over_6;
/// Functions for approximating $\pi/8$.
pub mod pi_over_8;
/// Functions for approximating the prime constant (the constant whose $n$th bit is 1 if and only if
/// $n$ is prime).
pub mod prime_constant;
/// Functions for approximating the Prouhet-Thue-Morse constant (the constant whose bits are the
/// Thue-Morse sequence).
pub mod prouhet_thue_morse_constant;
/// Functions for approximating Ramanujan's constant, $e^{\pi\sqrt{163}}$.
pub mod ramanujans_constant;
/// Functions for approximating $\sqrt{2}$.
pub mod sqrt_2;
/// Functions for approximating $\sqrt{2}/2=\sqrt{1/2}=1/\sqrt{2}$.
pub mod sqrt_2_over_2;
/// Functions for approximating $\sqrt{3}$.
pub mod sqrt_3;
/// Functions for approximating $\sqrt{3}/3=\sqrt{1/3}=1/\sqrt{3}$.
pub mod sqrt_3_over_3;
/// Functions for approximating $\sqrt{5}$.
pub mod sqrt_5;
/// Functions for approximating $\sqrt{5}/5=\sqrt{1/5}=1/\sqrt{5}$.
pub mod sqrt_5_over_5;
/// Functions for approximating $\sqrt{\pi}$.
pub mod sqrt_pi;
/// Functions for approximating $\tau=2\pi$.
pub mod tau;
/// Functions for approximating $2/\pi$.
pub mod two_over_pi;
/// Functions for approximating $2/\sqrt{\pi}$.
pub mod two_over_sqrt_pi;

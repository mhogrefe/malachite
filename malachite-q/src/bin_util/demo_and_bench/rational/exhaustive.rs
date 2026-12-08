// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_q::rational::exhaustive::{
    exhaustive_negative_rationals, exhaustive_non_negative_rationals, exhaustive_nonzero_rationals,
    exhaustive_positive_rationals, exhaustive_rationals,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_exhaustive_rationals);
    register_demo!(runner, demo_exhaustive_positive_rationals);
    register_demo!(runner, demo_exhaustive_negative_rationals);
    register_demo!(runner, demo_exhaustive_non_negative_rationals);
    register_demo!(runner, demo_exhaustive_nonzero_rationals);
}

fn demo_exhaustive_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, q) in exhaustive_rationals().take(limit).enumerate() {
        println!("exhaustive_rationals()[{i}] = {q}");
    }
}

fn demo_exhaustive_positive_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, q) in exhaustive_positive_rationals().take(limit).enumerate() {
        println!("exhaustive_positive_rationals()[{i}] = {q}");
    }
}

fn demo_exhaustive_negative_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, q) in exhaustive_negative_rationals().take(limit).enumerate() {
        println!("exhaustive_negative_rationals()[{i}] = {q}");
    }
}

fn demo_exhaustive_non_negative_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, q) in exhaustive_non_negative_rationals().take(limit).enumerate() {
        println!("exhaustive_non_negative_rationals()[{i}] = {q}");
    }
}

fn demo_exhaustive_nonzero_rationals(_gm: GenMode, _config: &GenConfig, limit: usize) {
    for (i, q) in exhaustive_nonzero_rationals().take(limit).enumerate() {
        println!("exhaustive_nonzero_rationals()[{i}] = {q}");
    }
}

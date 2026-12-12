#!/bin/bash
# Runs, in order: the doctests of the crate in the current directory (via doc_runner), Clippy
# over all of that crate's targets with warnings denied, and the house Dylint lints over the
# whole workspace (additional-lints.sh). Any failure fails the run. Extra arguments are passed
# through to doc_runner.
set -e
trap 'code=$?; if [ "$code" -ne 0 ]; then echo "RUNDOC FAILED (exit $code)" >&2; fi' EXIT
# Cap build parallelism unless the caller says otherwise: the child cargo invocations (including
# doc_runner's internal `cargo test`) do not inherit any -j flag, and uncapped runs have
# OOM-crashed this machine.
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
P=$PWD
ROOT=$(cd "$(dirname "$0")" && pwd)
(cd "$ROOT/../doc_runner" && cargo run --release -- "$P" keep "$@")
# doc_runner leaves the extracted-doctests crate behind (the `keep` argument) so that the house
# lints can run over the doc examples, which rustc-based lints cannot see in comment form. The
# MALACHITE_LINT_DOCTESTS variable turns off the lints' test-code exemptions: doc examples are
# documentation, not tests. The persistent target directory keeps the lint driver and dependency
# builds cached across runs, since the crate itself is regenerated every time. Incremental
# compilation is off: the regenerated crate and the path dependencies get new incremental session
# directories on most runs, which nothing reuses or removes (they had grown to 7.6 GB).
echo "Running the house lints on the extracted doctests"
DOCTESTS=$ROOT/../doctest_workspace/doctests
# Some house lints are inapplicable to teaching examples: docs construct values from literals,
# demonstrate the prec_round forms under Nearest, show the assign and by-value variants on
# purpose, compare bignums where a comparison is the subject matter, and never want const-block
# advice.
# The extracted crate declares the same feature names as the source crate (doc_runner writes
# them into its Cargo.toml), so the caller's feature flags are forwarded: extraction under
# `--features random` produces doctests for random-gated items, which only compile if the lint
# pass builds with those features too.
# Two warnings that only the lint toolchain's nightly rustc and Cargo emit are irrelevant here:
# - unstable_name_collisions: nightly has an unstable inherent `set_bit(self, u32, bool)` on the
#   primitive integers (feature `get_set_bit`), which the BitAccess doc examples' `x.set_bit(2)`
#   collides with; stable Rust has no such method.
# - cargo::unused_dependencies: the extracted crate's dependencies are used only by its test
#   target, not by its placeholder src/main.rs.
printf '\n[lints.cargo]\nunused_dependencies = "allow"\n' >> "$DOCTESTS/Cargo.toml"
(cd "$DOCTESTS" && MALACHITE_LINT_DOCTESTS=1 \
    DYLINT_RUSTFLAGS="-A runtime_literal_conversion -A redundant_nearest \
        -A assign_then_consumed_once -A assign_then_returned -A clone_with_ref_variant \
        -A use_const_block -A compare_with_primitive -A mul_div_by_power_of_2 \
        -A mul_div_by_power_of_2_literal -A use_fused_mul -A unstable_name_collisions" \
    CARGO_TARGET_DIR="$ROOT/../doctest_workspace/target" CARGO_INCREMENTAL=0 \
    cargo dylint --all -- --all-targets "$@")
rm -rf "$DOCTESTS"
# Dylint keeps its builds in one directory per lint toolchain, so each nightly bump of
# malachite-lints/rust-toolchain leaves the previous toolchain's builds behind (15 GB once). Remove
# every toolchain directory except the current one.
CHANNEL=$(sed -n 's/^channel = "\(nightly-[0-9-]*\)"$/\1/p' "$ROOT/malachite-lints/rust-toolchain")
if [ -z "$CHANNEL" ]; then
    echo "Could not read the lint toolchain channel; not pruning" >&2
else
    for dir in "$ROOT/../doctest_workspace/target/dylint/target" \
        "$ROOT/../doctest_workspace/target/dylint/libraries"; do
        if [ -d "$dir" ]; then
            find "$dir" -mindepth 1 -maxdepth 1 -type d -name 'nightly-*' ! -name "$CHANNEL-*" \
                -exec rm -rf {} +
        fi
    done
fi
echo "Running Clippy"
# The feature and target flags per crate match build.sh and additional-lints.sh.
case "$(basename "$P")" in
    malachite-base | malachite-nz | malachite-q | malachite-float)
        (cd "$P" && cargo clippy --all-targets --features bin_build -- -D warnings) ;;
    malachite-criterion-bench)
        (cd "$P" && cargo clippy -- -D warnings) ;;
    *)
        (cd "$P" && cargo clippy --all-targets -- -D warnings) ;;
esac
echo "Running the house lints"
bash "$ROOT/additional-lints.sh"

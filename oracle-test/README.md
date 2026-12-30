# oracle-test: differential testing against FLINT and Azurite, without FFI

This harness checks Malachite functions against other libraries by comparing text, not by
linking: a Malachite demo prints one `input = output` line per case, and an oracle re-reads the
file, recomputes every line, and exits nonzero on the first disagreement. It adds no FFI, no
`unsafe`, and no foreign build coupling to the Malachite crates themselves. Two oracles exist: a
small C program (the sources in `oracle/`) built against FLINT, and the `oracle` executable of
[Azurite](https://github.com/mhogrefe/azurite), a Lean library whose arithmetic is formally
verified, so that a disagreement there is a bug in Malachite, in a demo's output format, or in
the oracle's reading of Malachite's conventions, never in the reference.

Use it when no good Rust oracle exists — in particular for FLINT-specific functions that `rug`
(which wraps GMP and MPFR only) cannot reach, and for functions whose behavior on invalid input
(such as composite moduli for `mod_sqrt`) is easiest to pin down as "exactly what FLINT does."

## Prerequisites

- A **built FLINT source tree**. The FLINT source is deliberately not part of this repository.
  The default location is `../../flint-3.7.0-dev` relative to this directory (that is,
  `~/rust/flint-3.7.0-dev` when the Malachite repository is at `~/rust/malachite`); override it
  with the `MALACHITE_FLINT_DIR` environment variable. To build one:

  ```
  cd ~/rust/flint-3.7.0-dev
  ./bootstrap.sh
  ./configure --with-gmp=/opt/homebrew --with-mpfr=/opt/homebrew
  make -j 4
  make build/include
  ```

  This is a development snapshot, because the elliptic curve primality proving that the `ecpp_*`
  modes check is not in a FLINT release yet. Snapshots need care: a 3.3.0-dev snapshot was found to
  have a memory-corruption bug in its `fmpz` mpz allocator (flaky segfaults after a few thousand
  promotions), which the `sqrtmod_stress` oracle mode reproduces, so run the full FLINT oracle,
  including that mode, after moving to a new snapshot.

- For the Azurite oracle, an **Azurite checkout** that has fetched its Mathlib cache
  (`lake exe cache get`) and been built once (`lake build`), with the Lean toolchain (`elan`)
  installed. The default location is `../../../azurite` relative to this directory (that is,
  `~/azurite` when the Malachite repository is at `~/rust/malachite`); override it with the
  `MALACHITE_AZURITE_DIR` environment variable. The driver runs `lake build oracle` there before
  testing, which is a no-op when the executable is up to date.

## Running

```
cargo run --release -- flint
cargo run --release -- azurite
```

from this directory, or `cargo run --release` for both. `build.sh` runs them as two steps. For
FLINT, the driver compiles the oracle sources in `oracle/` on demand (into `target/`); for Azurite,
it builds `lake exe oracle` in the Azurite checkout. It then runs each registered Malachite demo in
all three generator modes (`exhaustive`, `random`, `special_random`) at 10000 lines each, checking
every run against the oracle, after the unit-test rows described below. Any disagreement fails the
run with the offending line reported.

The driver first collects a backend's checks, then orders them: the unit-test rows by path, and
then the demos by the path of the `demo_and_bench` file that registers each one (which mirrors the
layout of the crate's sources), keeping the order of the tables in `src/main.rs` within a file. A
demo name that no `demo_and_bench` file registers fails the run before anything runs. It builds
each crate's demo binary once (`cargo build --release --features bin_build`) and runs it directly,
falling back to `cargo run` for a crate whose binary does not load a library. The checks run on
`MALACHITE_ORACLE_JOBS` workers (4 by default), and each result is printed with a `[done/total]`
count. After a failure no new check starts; the ones running finish, and the run exits with an
error that names the failing check and, for a demo, the file holding its output. Each worker
writes its demos' output to its own file, `target/oracle-out/test-out-<worker>.txt`.

```
cargo run --release -- plan
cargo run --release -- plan azurite
```

print the ordered checks of both backends, or of one, without building or running anything. Set
`MALACHITE_ORACLE_FILTER` to run (or print) only the checks whose description, as printed, contains
it: `MALACHITE_ORACLE_FILTER=ln_gamma cargo run --release -- azurite`.

A run normally stops at the first failure. Set `MALACHITE_ORACLE_KEEP_GOING` to run every check
anyway, printing each failure as it happens and all of them at the end; the output of each failed
demo is kept in `target/oracle-out/failed-<n>.txt`. This is meant for moving to a new FLINT
snapshot, where several modes may change at once.

## Unit rows

Besides the generated cases, each backend checks hand-picked edge cases: the rows of Malachite's own
unit tests. A test records its rows for an oracle by calling, typically at the start of its row
closure,

```rust
oracle_row!(
    "azurite",
    "az_float_atan2",
    "({ysh}).atan2_prec_round({xsh}, {prec}, {rm}) = ({out_hex}, {o_out:?})"
);
```

with the backend, the oracle mode, and the row in the format that the mode reads (the format the
demos print). See `malachite_base::test_util::oracle_rows`, which also has helpers for rows whose
wording depends on the result, such as `3 is not even` or `x and y are incomparable`. The macro does
nothing unless the crate is built with its `oracle` feature. Code that exists only to record rows,
such as a loop over a table of inputs whose outputs Malachite computes, is marked
`#[cfg(feature = "oracle")]`.

The driver finds these calls in the `tests` directories of the crates, including calls in helper
functions and `macro_rules!` test helpers, which it traces to the tests that use them. It builds
each such crate's unit tests with `--features oracle`, runs the tests that contain the calls with
`MALACHITE_ORACLE_DUMP` set, and hands the recorded rows, in
`target/oracle-out/rows/<crate>/<mode>.txt`, to each mode, before the demos. These checks are
described as `unit-test rows of <crate> (<tests>) in mode <mode>`. `cargo run --release -- units`
checks them alone, for both backends, which is the quick loop while adding rows. Rows that an
oracle cannot check in reasonable time are listed in `SLOW_TEST_ROWS` in `src/main.rs`; the tests
still check them, and the run says how many it left out.

## Current oracles

| mode | FLINT function | Malachite demo |
|---|---|---|
| `fmpz_sqrtmod` | `fmpz_sqrtmod` | `demo_natural_mod_sqrt` (malachite-nz) |
| `n_sqrtmod` | `n_sqrtmod` | `demo_mod_sqrt_u64` (malachite-base) |
| `n_primitive_root_prime` | `n_primitive_root_prime` | `demo_*_primitive_root_prime` (malachite-base) |
| `fmpz_poly_scalar_smod_fmpz` | `fmpz_poly_scalar_smod_fmpz` | `demo_integer_polynomial_balanced_mod`, `_ref`, `_assign`, and `_small_moduli` (malachite-nz), plus unit rows |
| `_fmpz_vec_scalar_smod_fmpz` | `_fmpz_vec_scalar_smod_fmpz` | `demo_integer_vector_balanced_mod`, `_ref`, `_assign`, and `_small_moduli` (malachite-nz), plus unit rows; the oracle passes the modulus's absolute value, as for `fmpz_poly_scalar_smod_fmpz` |
| `_fmpz_mod_vec_scalar_div_fmpz_mod` | `_fmpz_mod_vec_scalar_div_fmpz_mod` for invertible divisors, and `fmpz_mod_divides` element by element otherwise | `demo_unsigned_vector_mod_div`, `_ref`, and `_invertible_divisor` (malachite-base) and `demo_unsigned_vector_mod_power_of_2_div`, `_ref`, and `_odd_divisor` (malachite-base), the same `natural_vector` demos (malachite-nz), plus unit rows; FLINT throws for a non-invertible divisor, so those lines are checked element by element, and modulo 1 the quotients must equal the (zero) elements; a power-of-2 line is checked with the modulus $2^k$, and for an even divisor Malachite's smallest quotients are verified directly |
| `_nmod_vec_invert` | `_nmod_vec_invert`, and `fmpz_invmod` for moduli of more than one word | `demo_unsigned_vector_mod_entrywise_inverse`, `_ref`, and `_units`, and `demo_unsigned_vector_mod_power_of_2_entrywise_inverse`, `_ref`, and `_odd` (malachite-base), the same `natural_vector` demos (malachite-nz), plus unit rows; a power-of-2 line is checked with the modulus $2^k$; FLINT assumes every element is invertible, so the oracle checks `None` against `fmpz_gcd` and compares inverses only when all exist; modulo 1 the inverses must equal the (zero) elements |
| `_fmpz_vec_multi_CRT_ui` | `_fmpz_vec_multi_CRT_ui` | `demo_natural_vector_multi_crt` and `demo_integer_vector_multi_balanced_crt`, each with an `_unrestricted_moduli` variant (malachite-nz), plus unit rows. FLINT aborts on unusable moduli, so a `None` line is checked against the documented conditions instead |
| `_fmpz_vec_content_chained` | `_fmpz_vec_content_chained` | `demo_integer_vector_content_chained` and `_ref_ref`, `demo_natural_vector_content_chained`, `_val_ref`, `_ref_val`, and `_ref_ref` (malachite-nz), and `demo_unsigned_vector_content_chained` and `_ref` (malachite-base), plus unit rows |
| `_fmpz_vec_lcm` | `_fmpz_vec_lcm` | `demo_natural_vector_to_element_lcm` and `_into_element_lcm`, and the same two for `integer_vector` (malachite-nz), plus unit rows |
| `_fmpz_ui_vec_prod` | `_fmpz_ui_vec_prod` | `demo_natural_product_of_unsigneds` and `_ref` (malachite-nz), plus unit rows |
| `fmpz_poly_scalar_mod_fmpz` | `fmpz_poly_scalar_mod_fmpz` | `demo_integer_polynomial_mod_op`, `_ref`, `_power_of_2_moduli`, and `_unsigned_u128` (malachite-nz), plus unit rows |
| `fmpz_poly_get_nmod_poly` | `fmpz_poly_get_nmod_poly` | `demo_integer_polynomial_mod_op_unsigned_*` for every word-sized type (malachite-nz), plus unit rows |
| `fmpz_mod_poly_set_fmpz_poly` | `fmpz_mod_poly_set_fmpz_poly` | `demo_natural_polynomial_rem`, `_ref`, `_assign`, `_special_moduli`, `_unsigned_*`, and `_unsigned_ref_*`, and `demo_natural_polynomial_mod_op` and `_mod_assign` (malachite-nz), plus unit rows |
| `fmpz_poly_evaluate_fmpz` | `fmpz_poly_evaluate_fmpz` | `demo_integer_polynomial_evaluate`, `_ref`, and `_long`, and the same three for `natural_polynomial` (malachite-nz), plus unit rows |
| `fmpz_poly_evaluate_horner_fmpz` | `fmpz_poly_evaluate_horner_fmpz` | `demo_integer_polynomial_evaluate_horner` and `demo_natural_polynomial_evaluate_horner` (malachite-nz), which checks the translation of the non-public Horner algorithm, plus unit rows |
| `fmpz_poly_evaluate_divconquer_fmpz` | `fmpz_poly_evaluate_divconquer_fmpz` | `demo_integer_polynomial_evaluate_divide_and_conquer` and `_long`, and the same two for `natural_polynomial` (malachite-nz), which check the translation of the non-public divide-and-conquer algorithm, plus unit rows |
| `fmpz_poly_evaluate_fmpq` | `fmpz_poly_evaluate_fmpq` | `demo_integer_polynomial_evaluate_rational`, `_ref`, and `_long` (malachite-q), plus unit rows |
| `fmpz_poly_evaluate_horner_fmpq` | `fmpz_poly_evaluate_horner_fmpq` | `demo_integer_polynomial_evaluate_rational_horner` (malachite-q), which checks the translation of the non-public Horner algorithm, plus unit rows |
| `fmpz_poly_evaluate_divconquer_fmpq` | `fmpz_poly_evaluate_divconquer_fmpq` | `demo_integer_polynomial_evaluate_rational_divide_and_conquer` and `_long` (malachite-q), which check the translation of the non-public divide-and-conquer algorithm, plus unit rows |
| `fmpq_poly_evaluate_fmpq` | `fmpq_poly_evaluate_fmpq` | `demo_rational_polynomial_evaluate` and `_ref` (malachite-q), plus unit rows; its inputs are read by `fmpq_poly_set_str_malachite` in `oracle/util.c` |
| `fmpq_poly_evaluate_fmpz` | `fmpq_poly_evaluate_fmpz` | `demo_rational_polynomial_evaluate_integer` and `_ref` (malachite-q), plus unit rows |
| `fmpz_mod_poly_evaluate_fmpz` | `fmpz_mod_poly_evaluate_fmpz`, with the modulus 2^pow or m | `demo_natural_polynomial_mod_power_of_2_evaluate`, `demo_natural_polynomial_mod_evaluate`, and their `_ref` versions (malachite-nz); `demo_unsigned_polynomial_mod_power_of_2_evaluate`, `demo_unsigned_polynomial_mod_evaluate`, and their `_ref` versions (malachite-base); plus unit rows |
| `fmpz_poly_evaluate_mod` | `fmpz_poly_evaluate_mod` | `demo_integer_polynomial_mod_evaluate_u64` (malachite-nz), plus unit rows |
| `fmpq_poly_add` | `fmpq_poly_add` | `demo_rational_polynomial_add` and its `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions (malachite-q), plus unit rows; identically written operands take FLINT's aliased path |
| `fmpq_poly_sub` | `fmpq_poly_sub` | the same six `demo_rational_polynomial_sub` demos (malachite-q), plus unit rows |
| `fmpz_poly_add_series` | `fmpz_poly_add_series` | `demo_integer_polynomial_add_truncated`, `demo_natural_polynomial_add_truncated`, and their `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions (malachite-nz), plus unit rows |
| `_fmpz_poly_mul`, `_fmpz_poly_mullow`, `_fmpz_poly_mulhigh`, `_fmpz_poly_mulmid`, `_fmpz_poly_sqr`, `_fmpz_poly_sqrlow`, and their `_classical`, `_karatsuba`, `_KS`, and `_SS` versions, and `_fmpz_poly_mul_mid_default_mpn_ctx` | the FLINT function of the same name (`_sqr_SS` and `_sqrlow_SS` call `_fmpz_poly_mul_SS` and `_fmpz_poly_mullow_SS` with the same operand twice), except the `_karatsuba` modes: FLINT 3.7 has no Karatsuba versions, so they call the general function (`_mulhigh_karatsuba_n` calls `_fmpz_poly_mulhigh_classical` from n − 1 on) | the slice-level `IntegerPolynomial` multiplication demos (malachite-nz), plus unit rows; see `oracle/fmpz_poly_mul_slices.c`. Where FLINT's Schönhage–Strassen result differs from its classical product (FLINT 3.6.0's `_fmpz_vec_set_fft` can get a sign wrong), the classical product is compared |
| `fmpz_poly_mulmid` | `fmpz_poly_mulmid`, with bounds past the end of the product clamped to it; where FLINT's result differs from `fmpz_poly_mulmid_classical`, the classical one is compared | `demo_integer_polynomial_mul_middle`, `demo_natural_polynomial_mul_middle`, and their `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions (malachite-nz), plus unit rows |
| `fmpz_poly_inv_series` | `fmpz_poly_inv_series`, `_basecase`, and `_newton`, where the constant coefficient is 1 or -1; `None` must be exactly where it is not (FLINT does not check), and length 0 must give 0 | `demo_integer_polynomial_inverse_truncated`, `_ref`, `_unit`, and `_unit_ref` (malachite-nz), plus unit rows |
| `fmpz_poly_div_series` | `fmpz_poly_div_series`, `_basecase`, and `_divconquer`; since FLINT throws on a non-integral quotient, `fmpq_poly_div_series` first decides whether there is one, and `None` must be exactly where there is not or the divisor's constant coefficient is 0; length 0 must give 0 | `demo_integer_polynomial_div_truncated`, its `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions, and `demo_integer_polynomial_checked_div_truncated`, `_ref_ref`, and `_exact` (malachite-nz), plus unit rows |
| `mpn_addmod_2expp1_1`, `flint_mpn_sumdiff_n`, `mpn_normmod_2expp1`, `mpn_negmod_2expp1`, `mpn_mul_2expmod_2expp1`, `mpn_div_2expmod_2expp1`, `fft_adjust`, `fft_adjust_sqrt2`, `butterfly_lshB`, `butterfly_rshB`, the `fft_`/`ifft_` butterflies and transforms, `flint_mpn_mulmod_2expp1_basecase`, `fft_naive_convolution_1`, `_fft_mulmod_2expp1`, `fft_mulmod_2expp1`, `fft_adjust_limbs`, `fft_split_limbs`, `fft_split_bits`, `fft_combine_limbs`, `fft_combine_bits`, `fft_convolution`, `_fmpz_vec_get_fft`, and `_fmpz_vec_set_fft` | the FLINT function of the same name | the demos of the port of FLINT's `fft` module, `natural::arithmetic::mul::schonhage_strassen` (malachite-nz), some with fewer lines because theirs are long, plus unit rows; see `oracle/fft.c`. Residues are compared limb for limb; `_` in a result matches anything. The `_fmpz_vec_set_fft` mode applies the fix FLINT made to its sign test after 3.6.0 (commit 7ad753d51c) |
| `fmpz_poly_sub_series` | `fmpz_poly_sub_series` | the same six `demo_integer_polynomial_sub_truncated` demos (malachite-nz), plus unit rows |
| `fmpq_poly_add_series` | `fmpq_poly_add_series` | `demo_rational_polynomial_add_truncated` and its `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions (malachite-q), plus unit rows; identically written operands take FLINT's aliased path |
| `fmpq_poly_sub_series` | `fmpq_poly_sub_series` | the same six `demo_rational_polynomial_sub_truncated` demos (malachite-q), plus unit rows |
| `mod_power_of_2_taylor_shift` | `fmpz_mod_poly_compose` with modulus $2^k$ and inner polynomial $x + c$, and `nmod_poly_taylor_shift_horner` when $2^k$ fits in a word (`nmod_poly_taylor_shift` assumes a prime modulus for long polynomials) | `demo_unsigned_polynomial_mod_power_of_2_taylor_shift_u8`/`_u64` (malachite-base) and `demo_natural_polynomial_mod_power_of_2_taylor_shift` (malachite-nz), each with `_ref`, `_assign`, `_long`, and `_small_shift`, plus unit rows |
| `fmpq_poly_compose` | `fmpq_poly_compose` | `demo_rational_polynomial_compose`, `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, `_assign_ref`, `_long`, and `_linear` (malachite-q), plus unit rows |
| `mod_compose` | `fmpz_mod_poly_compose` with modulus $m$, and `nmod_poly_compose` when $m$ fits in a word | `demo_unsigned_polynomial_mod_compose_u8`/`_u64` (malachite-base) and `demo_natural_polynomial_mod_compose` (malachite-nz), each with `_ref` and `_assign`, plus unit rows |
| `mod_power_of_2_compose` | `fmpz_mod_poly_compose` with modulus $2^k$, and `nmod_poly_compose` when $2^k$ fits in a word | `demo_unsigned_polynomial_mod_power_of_2_compose_u8`/`_u64` (malachite-base) and `demo_natural_polynomial_mod_power_of_2_compose` (malachite-nz), each with `_ref` and `_assign`, plus unit rows |
| `mod_div_series` | `fmpz_mod_poly_div_series` with modulus $m$, and `nmod_poly_div_series` when $m$ fits in a word; FLINT aborts on a divisor whose constant coefficient is not invertible, so `None` (from the `checked_` demos) is checked against `fmpz_gcd`, and the quotient modulo $x^0$ or 1 must be 0 | `demo_unsigned_polynomial_mod_div_truncated_u8`/`_u64`, `_ref_ref_u128`, `_assign_u64`, and `_long_u64`, and `demo_unsigned_polynomial_checked_mod_div_truncated_u8` and `_ref_ref_u64` (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_div_rem` | `fmpz_mod_poly_divrem`, `fmpz_mod_poly_div`, and `fmpz_mod_poly_rem` with modulus $m$, and `nmod_poly_divrem`, `nmod_poly_div`, and `nmod_poly_rem` when $m$ fits in a word, and, for the `_precomputed` methods, also `fmpz_mod_poly_divrem_newton_n_preinv`, `fmpz_mod_poly_div_newton_n_preinv`, `nmod_poly_divrem_newton_n_preinv`, and `nmod_poly_div_newton_n_preinv` where FLINT allows the lengths; FLINT aborts on a divisor that is 0 or whose leading coefficient is not invertible, so `None` (from the `checked_` demos) is checked against `fmpz_gcd`, and every result modulo 1 must be 0 | `demo_unsigned_polynomial_mod_div_rem_u8`/`_u64`, `_ref_ref_u128`, `demo_unsigned_polynomial_mod_div_assign_rem_u64`, `demo_unsigned_polynomial_checked_mod_div_rem_u8` and `_ref_ref_u64`, and the `mod_quotient` and `mod_rem` versions, and the `_precomputed` versions of these (malachite-base), the `demo_natural_polynomial_` versions without type suffixes, the `_precomputed` ones included (malachite-nz), plus unit rows |
| `mod_power_of_2_div_rem` | as `mod_div_rem`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_div_rem` demos (malachite-base and malachite-nz), plus unit rows |
| `mod_mul_mod_polynomial` | `fmpz_mod_poly_mulmod` with modulus $m$, and `nmod_poly_mulmod` when $m$ fits in a word; for the `_precomputed` methods, also `fmpz_mod_poly_mulmod_preinv` and `nmod_poly_mulmod_preinv`; every result modulo 1 must be 0 | `demo_unsigned_polynomial_mod_mul_mod_polynomial_u8`, `_ref_ref_u64`, `demo_unsigned_polynomial_mod_mul_mod_polynomial_assign_u128`, and the `_precomputed` versions (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_mul_mod_polynomial` | as `mod_mul_mod_polynomial`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_mul_mod_polynomial` demos (malachite-base and malachite-nz), plus unit rows |
| `mod_compose_mod_polynomial` | `fmpz_mod_poly_compose_mod` and `_horner` with modulus $m$, and `_brent_kung` when the outer polynomial is shorter than the modulus; the same `nmod_poly` functions when $m$ fits in a word; for the `_precomputed` methods, also `compose_mod_brent_kung_preinv`, and for the `_precomputed_powers` methods, `precompute_matrix` and `compose_mod_brent_kung_precomp_preinv`; every result modulo 1 must be 0 | `demo_unsigned_polynomial_mod_compose_mod_polynomial_u8`, `_ref_ref_u64`, `_assign_u128`, and the `_precomputed` and `_precomputed_powers` versions (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_compose_mod_polynomial` | as `mod_compose_mod_polynomial`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_compose_mod_polynomial` demos (malachite-base and malachite-nz), plus unit rows |
| `mod_revert_series` | `gr_poly_revert_series` and `_newton` over `fmpz_mod` with modulus $m$, `_lagrange` and `_lagrange_fast` whenever they succeed, and `nmod_poly_revert_series` when $m$ fits in a word; inputs without an inverse must give `None`, a reversible input with $n < 2$ must give 0, and every result modulo 1 must be 0 | `demo_unsigned_polynomial_mod_compositional_inverse_truncated_u8`, `_ref_u64`, and `_u128` (malachite-base), `demo_natural_polynomial_mod_compositional_inverse_truncated` and its `_val_ref`, `_ref_val`, and `_ref_ref` versions (malachite-nz), plus unit rows |
| `mod_power_of_2_revert_series` | as `mod_revert_series`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_compositional_inverse_truncated` demos (malachite-base and malachite-nz), plus unit rows |
| `fmpz_poly_revert_series` | `fmpz_poly_revert_series` and `fmpq_poly_revert_series`, `_lagrange`, `_lagrange_fast`, and `_newton`, when the constant coefficient is 0 and the coefficient of $x$ is $\pm 1$; other inputs must give `None` | `demo_integer_polynomial_compositional_inverse_truncated` and `_ref` (malachite-nz), plus unit rows |
| `fmpq_poly_revert_series` | `fmpq_poly_revert_series`, `_lagrange`, `_lagrange_fast`, and `_newton`, and `fmpz_poly_revert_series` for integer inputs with coefficient of $x$ equal to $\pm 1$, when the constant coefficient is 0 and the coefficient of $x$ is nonzero; other inputs must give `None` | `demo_rational_polynomial_compositional_inverse_truncated` and `_ref` (malachite-q), plus unit rows |
| `mod_pow_mod_polynomial` | `fmpz_mod_poly_powmod_ui_binexp` with modulus $m$, and `nmod_poly_powmod_ui_binexp` when $m$ fits in a word; for the `_precomputed` methods, also `fmpz_mod_poly_powmod_ui_binexp_preinv` and `nmod_poly_powmod_ui_binexp_preinv`, and, for a base of x, `fmpz_mod_poly_powmod_x_fmpz_preinv` and `nmod_poly_powmod_x_ui_preinv`; every result modulo 1 must be 0 | `demo_unsigned_polynomial_mod_pow_mod_polynomial_u8`, `_ref_ref_u64`, `demo_unsigned_polynomial_mod_pow_mod_polynomial_assign_u128`, and the `_precomputed` versions (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_pow_mod_polynomial` | as `mod_pow_mod_polynomial`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_pow_mod_polynomial` demos (malachite-base and malachite-nz), plus unit rows |
| `mod_div_exact` | `fmpz_mod_poly_divides` with modulus $m$, and `nmod_poly_divides` and `nmod_poly_divexact` when $m$ fits in a word; the `mod_div_exact` demos divide only exactly, so FLINT must find the divisor dividing the dividend, with the same quotient, while `None` and `false` (from the `checked_` and `divisible_by` demos) mean it does not | `demo_unsigned_polynomial_mod_div_exact_u8`/`_u64`, `_ref_ref_u128`, `_assign_u32`, `demo_unsigned_polynomial_checked_mod_div_exact_u8` and `_ref_ref_u64`, and `demo_unsigned_polynomial_mod_divisible_by_u16` and `_ref_ref_u64` (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_div_exact` | as `mod_div_exact`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_div_exact` demos (malachite-base and malachite-nz), plus unit rows |
| `mod_remove_power` | `fmpz_mod_poly_remove` with modulus $m$, and `nmod_poly_remove` when $m$ fits in a word; modulo 1 the result must be `(0, 0)` | `demo_unsigned_polynomial_mod_remove_power_u8`/`_u64`, `_ref_ref_u128`, and `_assign_u32` (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_remove_power` | as `mod_remove_power`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_remove_power` demos, plus unit rows |
| `mod_div_root` | `fmpz_mod_poly_divrem` by $x - c$ and `fmpz_mod_poly_evaluate_fmpz` with modulus $m$, and `nmod_poly_div_root` when $m$ fits in a word | `demo_unsigned_polynomial_mod_div_root_u8`/`_u64`, `_ref_u128`, and `_assign_u32` (malachite-base), the `demo_natural_polynomial_` versions without type suffixes (malachite-nz), plus unit rows |
| `mod_power_of_2_div_root` | as `mod_div_root`, with modulus $2^k$ | the `mod_power_of_2_` versions of the `mod_div_root` demos, plus unit rows |
| `fmpz_poly_pseudo_divrem` | `fmpz_poly_pseudo_divrem_basecase`, whose exponent is the least and must match exactly, and `fmpz_poly_pseudo_divrem`, `fmpz_poly_pseudo_div`, `fmpz_poly_pseudo_rem`, and `fmpz_poly_pseudo_divrem_cohen`, which must match up to a power of the divisor's leading coefficient | `demo_integer_polynomial_pseudo_div_rem`, `_ref_ref`, `demo_integer_polynomial_pseudo_div_assign_rem`, and the `pseudo_div` and `pseudo_rem` demos (malachite-nz), plus unit rows |
| `fmpz_poly_divrem` | `fmpz_poly_divrem`, `fmpz_poly_div`, and `fmpz_poly_rem`, where Malachite divides; `None` must be where the exact `_fmpz_poly_divrem` fails or the divisor is 0 | `demo_integer_polynomial_div_rem`, `_ref_ref`, `demo_integer_polynomial_div_assign_rem`, `demo_integer_polynomial_checked_div_rem` and `_ref_ref`, and the `div`, `rem_by_polynomial`, `checked_div`, and `checked_rem` demos (malachite-nz), plus unit rows |
| `fmpz_poly_divexact` | `fmpz_poly_divides` and `fmpz_poly_divexact` | `demo_integer_polynomial_div_exact_by_polynomial`, `_ref_ref`, `_assign`, `demo_integer_polynomial_checked_div_exact` and `_divisible`, and `demo_integer_polynomial_divisible_by` and `_ref_ref` (malachite-nz), plus unit rows |
| `fmpz_poly_remove` | `fmpz_poly_remove`, except for a constant divisor when the dividend's value at 1 is 0, where FLINT divides by zero and $$b^e s = a$$ is checked instead | `demo_integer_polynomial_remove_power`, `_ref_ref`, and `_assign` (malachite-nz), plus unit rows |
| `fmpz_poly_div_root` | `fmpz_poly_div_root_fmpz` and `fmpz_poly_evaluate_fmpz` | `demo_integer_polynomial_div_root`, `_ref_ref`, and `_assign` (malachite-nz), plus unit rows |
| `mod_power_of_2_div_series` | the same, with modulus $2^k$ | the `mod_power_of_2_div_truncated` versions of the same demos (malachite-base and malachite-nz), plus unit rows |
| `mod_inverse_series` | `fmpz_mod_poly_inv_series` with modulus $m$, and `nmod_poly_inv_series` when $m$ fits in a word; FLINT aborts on a constant coefficient that is not invertible, so `None` is checked against `fmpz_gcd`, and the inverse modulo $x^0$ or 1 must be 0 | `demo_unsigned_polynomial_mod_inverse_truncated_u8`/`_u64`, `_ref_u128`, and `_long_u64` (malachite-base) and `demo_natural_polynomial_mod_inverse_truncated`, `_val_ref`, `_ref_ref`, and `_long` (malachite-nz), plus unit rows |
| `mod_power_of_2_inverse_series` | the same, with modulus $2^k$ | `demo_unsigned_polynomial_mod_power_of_2_inverse_truncated_u8`/`_u64`, `_ref_u128`, and `_long_u64` (malachite-base) and `demo_natural_polynomial_mod_power_of_2_inverse_truncated`, `_ref`, and `_long` (malachite-nz), plus unit rows |
| `mod_compose_series` | `fmpz_mod_poly_compose` with modulus $m$, truncated; `fmpz_poly_compose_series`, reduced modulo $m$; and `nmod_poly_compose_series` when $m$ fits in a word | `demo_unsigned_polynomial_mod_compose_truncated_u8`/`_u64`, `_ref_ref_u64`, `_assign_ref_u64`, and `_long_u64` (malachite-base) and `demo_natural_polynomial_mod_compose_truncated`, `_val_ref`, `_ref_ref`, `_assign_ref`, and `_long` (malachite-nz), plus unit rows |
| `mod_power_of_2_compose_series` | `fmpz_mod_poly_compose` with modulus $2^k$, truncated; `fmpz_poly_compose_series`, reduced modulo $2^k$; and `nmod_poly_compose_series` when $2^k$ fits in a word | `demo_unsigned_polynomial_mod_power_of_2_compose_truncated_u8`/`_u64`, `_ref_ref_u64`, `_assign_u64`, and `_long_u64` (malachite-base) and `demo_natural_polynomial_mod_power_of_2_compose_truncated`, `_ref_ref`, `_assign`, and `_long` (malachite-nz), plus unit rows |
| `fmpz_poly_compose` | `fmpz_poly_compose`, `fmpz_poly_compose_horner`, and `fmpz_poly_compose_divconquer`, each on every line | `demo_integer_polynomial_compose`, `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, `_assign_ref`, `_long`, `_linear`, `_horner`, and `_divide_and_conquer`, and `demo_natural_polynomial_compose` with the same suffixes up to `_linear` (malachite-nz), plus unit rows |
| `fmpz_poly_compose_series` | `fmpz_poly_compose_series`, `fmpz_poly_compose_series_horner`, and `fmpz_poly_compose_series_brent_kung`, each on every line | `demo_integer_polynomial_compose_truncated` and `demo_natural_polynomial_compose_truncated`, each with `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, `_assign_ref`, and `_long` (malachite-nz), plus unit rows |
| `fmpq_poly_compose_series` | `fmpq_poly_compose_series`, `fmpq_poly_compose_series_horner`, `fmpq_poly_compose_series_brent_kung`, and `fmpq_poly_compose_series_kinoshita_li`, each on every line | `demo_rational_polynomial_compose_truncated`, `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, `_assign_ref`, and `_long` (malachite-q), plus unit rows |
| `mod_taylor_shift` | `fmpz_mod_poly_compose` with modulus $m$ and inner polynomial $x + c$, and `nmod_poly_taylor_shift_horner` when $m$ fits in a word (`nmod_poly_taylor_shift` assumes a prime modulus for long polynomials) | `demo_unsigned_polynomial_mod_taylor_shift_u8`/`_u64` (malachite-base) and `demo_natural_polynomial_mod_taylor_shift` (malachite-nz), each with `_ref`, `_assign`, `_long`, and `_small_shift`, plus unit rows |
| `fmpq_poly_taylor_shift` | `fmpq_poly_compose` with the inner polynomial $x + c$, since FLINT has no rational Taylor shift | `demo_rational_polynomial_taylor_shift`, `_ref`, `_assign`, `_long`, and `_integer_shift` (malachite-q), plus unit rows |
| `fmpz_poly_taylor_shift` | `fmpz_poly_taylor_shift`, `_horner`, `_divconquer`, and `_multi_mod`, which must all agree | `demo_integer_polynomial_taylor_shift`, `_ref`, `_assign`, `_long`, and `_small_shift`, and the same `natural_polynomial` demos (malachite-nz), plus unit rows |
| `fmpz_poly_bit_pack` | `fmpz_poly_bit_pack`, or `fmpz_poly_evaluate_fmpz` at $2^b$ when $b = 0$ or a coefficient is wider than its field | `demo_integer_polynomial_bit_pack`, `_ref`, and `_small_bits`, and the same three for `natural_polynomial` (malachite-nz), plus unit rows |
| `fmpz_poly_bit_unpack` | `fmpz_poly_bit_unpack` | `demo_integer_polynomial_bit_unpack` and `_ref` (malachite-nz), plus unit rows |
| `fmpz_poly_bit_unpack_unsigned` | `fmpz_poly_bit_unpack_unsigned` | `demo_natural_polynomial_bit_unpack` and `_ref` (malachite-nz), plus unit rows |
| `fmpz_mat_mul` | `fmpz_mat_mul` | `demo_integer_matrix_mul` and its `_val_ref`, `_ref_val`, `_ref_ref`, `_assign`, and `_assign_ref` versions, and the same six `natural_matrix` demos (malachite-nz), plus unit rows; and, in the random modes with fewer lines, `_large_dimensions_small_elements`, `_large_dimensions_double_word_elements`, `_large_elements`, and `_large_dimensions_and_elements`, which enlarge the random sizes to reach the blocked and double-word kernels, Waksman's and Strassen's algorithms, and the multimodular algorithm. Matrices are read by `fmpz_mat_init_set_str_malachite` in `oracle/util.c` |
| `nmod_mat_mul` | `nmod_mat_mul` | `demo_unsigned_matrix_mod_mul_matrix`, `_assign`, and `_small_moduli` (malachite-base), plus unit rows; and, in the random modes with 5 lines, `_large_dimensions`, which reaches Strassen's algorithm |
| `sqrtmod_stress` | `fmpz_sqrtmod` | none — a memory-stress diagnostic, run manually |
| `fmpz_mat_permanent` | `fmpz_mat_permanent` | `demo_integer_matrix_permanent`, `_dense`, `_cofactor`, and `_glynn`, and `demo_natural_matrix_permanent` (malachite-nz); the matrices have dimension at most 8, so FLINT always succeeds |
| `fmpq_mat_permanent` | `fmpq_mat_permanent` | `demo_rational_matrix_permanent` (malachite-q) |
| `fmpz_mat_det_sign` | the sign of `fmpz_mat_det` | `demo_integer_matrix_determinant_sign` and `_low_rank` and `demo_natural_matrix_determinant_sign` (malachite-nz) |
| `fmpq_mat_det_sign` | the sign of `fmpq_mat_det` | `demo_rational_matrix_determinant_sign` and `_low_rank` (malachite-q) |
| `fmpz_mod_mat_det_power_of_2` | `fmpz_mod_mat_det` modulo $2^k$ | `demo_unsigned_matrix_mod_power_of_2_determinant` (malachite-base) and `demo_natural_matrix_mod_power_of_2_determinant` (malachite-nz); modulo $2^0 = 1$ the determinant must be 0 |
| `fmpz_mat_permanent_power_of_2` | `fmpz_mat_permanent`, reduced modulo $2^k$ | `demo_unsigned_matrix_mod_power_of_2_permanent` (malachite-base) and `demo_natural_matrix_mod_power_of_2_permanent` (malachite-nz); the matrices have dimension at most 8; modulo $2^0 = 1$ the permanent must be 0 |
| `fmpz_mat_permanent_mod` | `fmpz_mat_permanent`, reduced modulo $m$ | `demo_unsigned_matrix_mod_permanent` (malachite-base) and `demo_natural_matrix_mod_permanent` (malachite-nz); the matrices have dimension at most 8 |
| `fmpz_mat_similarity` | `fmpz_mat_similarity` | `demo_integer_matrix_similarity_transform` (malachite-nz) |
| `fmpz_mat_charpoly` | `fmpz_mat_charpoly` | `demo_integer_matrix_characteristic_polynomial` and `demo_natural_matrix_characteristic_polynomial` (malachite-nz) |
| `fmpz_mat_charpoly_bound` | `fmpz_mat_charpoly_bound`, compared exactly | `demo_integer_matrix_characteristic_polynomial_bound` (malachite-nz) |
| `fmpq_mat_charpoly` | `fmpq_mat_charpoly` | `demo_rational_matrix_characteristic_polynomial` and `_ref` (malachite-q), plus unit rows |
| `fmpz_mod_mat_charpoly_power_of_2` | `fmpz_mod_mat_charpoly` modulo $2^k$ | `demo_unsigned_matrix_mod_power_of_2_characteristic_polynomial` and `_ref` (malachite-base) and `demo_natural_matrix_mod_power_of_2_characteristic_polynomial` and `_ref` (malachite-nz); modulo $2^0 = 1$ the result must be 0 |
| `fmpz_mod_mat_charpoly` | `fmpz_mod_mat_charpoly` | `demo_unsigned_matrix_mod_characteristic_polynomial`, `_ref`, and `_large_dimensions` (malachite-base) and `demo_natural_matrix_mod_characteristic_polynomial`, `_ref`, `_large_moduli`, and `_large_dimensions` (malachite-nz), plus unit rows |
| `fmpq_mat_similarity` | `fmpq_mat_similarity` | `demo_rational_matrix_similarity_transform` (malachite-q) |
| `nmod_mat_similarity` | `nmod_mat_similarity` | `demo_unsigned_matrix_mod_similarity_transform_u64` (malachite-base); modulo 1 the result must be 0 |
| `fmpz_mod_mat_similarity` | `fmpz_mod_mat_similarity` | `demo_natural_matrix_mod_similarity_transform` (malachite-nz); modulo 1 the result must be 0 |
| `fmpz_mod_mat_similarity_power_of_2` | `fmpz_mod_mat_similarity` modulo $2^k$ | `demo_unsigned_matrix_mod_power_of_2_similarity_transform_u64` (malachite-base) and `demo_natural_matrix_mod_power_of_2_similarity_transform` (malachite-nz); modulo $2^0 = 1$ the result must be 0 |

| `arf_classification` | the `arf_t` predicates `arf_is_nan`, `arf_is_inf`, `arf_is_zero`, `arf_is_finite`, `arf_is_normal`, and `arf_sgn` | `demo_big_exponent_float_is_nan`, `_is_finite`, `_is_infinite`, `_is_zero`, `_is_normal`, `_is_sign_positive`, `_is_sign_negative`, `_classify`, `_into_non_nan`, `_to_non_nan`, `_into_finite`, and `_to_finite` (malachite-float) |
| `arf_get` | `arf_get_fmpz_2exp` and `arf_bits` | `demo_big_exponent_float_get_exponent`, `_get_prec`, `_to_significand`, `_into_significand`, `_significand_ref`, `_complexity`, and `_significant_bits` (malachite-float) |
| `arf_set_round` | `arf_set_round` | `demo_big_exponent_float_round_to_prec_round` and `_round_to_prec`, each with `_ref` and `_assign` versions (malachite-float) |
| `arf_hex` | `arf_get_fmpz_2exp`, with the hexadecimal text built independently | `demo_big_exponent_float_to_lower_hex_string`, `_to_upper_hex_string`, and `_debug` (malachite-float) |
| `arf_set_fmpz` | `arf_set_fmpz`, rounded with `arf_set_round` | `demo_big_exponent_float_from_natural`, `_from_integer`, `_from_u64`, and `_from_i64`, the `_prec` and `_prec_round` versions of the first two, `_const_from_unsigned`, `_const_from_signed`, `_from_unsigned_prec_round`, and `_from_signed_prec_round` (malachite-float) |
| `arf_set_d` | `arf_set_d`, rounded with `arf_set_round` | `demo_big_exponent_float_from_f64` and `_from_primitive_float_prec_round` (malachite-float) |
| `arf_fmpq` | `arf_fmpz_div_fmpz` | `demo_big_exponent_float_from_rational_prec_round`, `_from_rational_prec`, `_try_from_rational`, and `_convertible_from_rational` (malachite-float) |
| `arf_get_fmpz` | `arf_get_fmpz` and `arf_get_fmpq` | the conversions of `BigExponentFloat` to `Natural`, `Integer`, `Rational`, the Gaussian types, `u64`, and `i64` (`rounding_from`, `try_from`, and `convertible_from` demos), and `demo_big_exponent_float_is_integer`, `_is_real`, and `_is_gaussian_integer` (malachite-float) |
| `arf_get_d` | `arf_get_d` | `demo_big_exponent_float_f64_rounding_from`, `_f64_try_from`, and `_f64_convertible_from` (malachite-float) |
| `arf_mantissa` | `arf_get_fmpz_2exp` and `arf_frexp` | `demo_big_exponent_float_raw_mantissa_and_exponent`, `_integer_mantissa_and_exponent`, `_from_integer_mantissa_and_exponent`, `_sci_mantissa_and_exponent`, and `_sci_mantissa_and_exponent_round` (malachite-float) |
| `arf_string` | a reparse of the output in base 2^k (`arf_parse_base`), compared with `arf_equal` | `demo_big_exponent_float_to_string_base`, `_to_string_base_upper`, `_to_binary_string`, `_to_octal_string`, and `_from_string_base` (malachite-float) |
| `arf_cmp` | `arf_cmp` and `arf_cmpabs`, and exact comparisons with rationals through `arf_get_fmpq` | the 96 equality and comparison demos of `BigExponentFloat` with itself, `Float`, `Natural`, `Integer`, `Rational`, the Gaussian types, and primitive integers and floats, by value and by absolute value (malachite-float) |
| `arf_cmp_total` | the total order of `ComparableBigExponentFloat`, built on `arf_cmp` | `demo_comparable_big_exponent_float_cmp`, `demo_comparable_big_exponent_float_ref_cmp`, `_ref_cmp_abs`, and `_ref_eq` (malachite-float) |
| `arf_min_max` | selection with `arf_cmp`, then `arf_set_round` or `arf_fmpz_div_fmpz` | `demo_big_exponent_float_min` and `_max`, with their `_prec`, `_prec_round`, `_rational_prec`, and `_rational_prec_round` versions (malachite-float) |
| `arf_arithmetic` | `arf_add`, `arf_sub`, `arf_mul`, `arf_div`, `arf_ui_div`, `arf_sqrt`, `arf_rsqrt`, `arf_addmul`, `arf_submul`, `arf_sum`, and `arb_pow_fmpz`; MPFR's `mpfr_rootn_ui`, `mpfr_rootn_si`, and `mpfr_pow_si` for roots and powers | the `BigExponentFloat` arithmetic demos: negation, absolute value, sign, shifts, addition, subtraction, multiplication, squaring, division, reciprocals, square roots, the fused operations, sums, products, dot products, the `Rational`-mixed operations, reciprocal square roots, cube roots, `root_u`, `root_s`, `pow_u`, `pow_s`, `pow_integer`, and `hypot` (malachite-float) |
| `arf_misc` | MPFR's `mpfr_fmodquo`, `mpfr_remainder`, `mpfr_remquo`, `mpfr_rint`, `mpfr_round`, `mpfr_rint_round`, `mpfr_rint_trunc`, and `mpfr_frac`, and FLINT's `arf_add` and `arf_sub` | `demo_big_exponent_float_average`, `_positive_difference`, `_rem`, `_ieee_remainder`, and `_rem_and_quotient_bits` (exact and rounded), the `round_to_integer` family, `_fractional_part`, `_integer_and_fractional_parts`, `_conjugate`, `_abs_squared`, `_is_unit`, `_canonicalize_unit`, `_canonicalize_gaussian_unit`, `_canonical_unit_i_pow`, `_rem_unsigned` (exact and rounded, checked as the remainder by the exact `u64`), `_ieee_remainder_and_quotient_bits` (exact and rounded, with `mpfr_remquo`), `_power_of_2_u64` and `_power_of_2_i64` (checked against `arf_mul_2exp_fmpz`), and `_is_power_of_2` (malachite-float) |
| `arf_misc_rational` | exact `fmpq` arithmetic, with `fmpz_powm` for huge exponents | `demo_big_exponent_float_positive_difference_rational`, `_rem_rational`, `_ieee_remainder_rational`, `_rem_rational_and_quotient_bits`, and `_ieee_remainder_rational_and_quotient_bits`, and `demo_big_exponent_float_rational_positive_difference_big_exponent_float`, `_rational_rem_big_exponent_float`, `_rational_ieee_remainder_big_exponent_float`, and the last two's `_and_quotient_bits` versions, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_agm` | arb ball arithmetic (`arb_agm`), bracketing the result between neighbors with one more bit; special values from Malachite's documentation (MPFR's, as FLINT has no AGM of `arf_t`s); equal arguments rounded exactly | `demo_big_exponent_float_agm`, `_agm_rational`, and `_agm_big_exponent_float_rational`, each in `_prec_round` and `_prec` forms, plus a `_prec_round_in_domain` form of the first and last, whose arguments are all positive (malachite-float) |
| `arf_beta` | arb ball arithmetic (`arb_lgamma`, or `arb_gamma` and `arb_rgamma` if an argument is negative), bracketing the result between neighbors with one more bit; exactly, as $(n-1)!/(x(x+1)\cdots(x+n-1))$, if an argument is a positive integer $n \leq 64$, and exactly 0 at the zeros; special values from Malachite's documentation; for the logarithms, the difference of the values of `arb_lgamma` if both arguments are positive, and otherwise the logarithm of the ball or fraction | `demo_big_exponent_float_beta`, `_beta_rational`, and `_beta_big_exponent_float_rational`, and the same with `ln_beta` and `ln_abs_beta`, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_atrig` | arb ball arithmetic (`arb_asin`, `arb_acos`, `arb_atan`, `arb_atan2`, with reciprocals for acot, asec, and acsc), bracketing the result between neighbors with one more bit; special values and Niven's rational angles exact; a value within a tiny amount of a simple dyadic number (a tiny argument, or a multiple of u/4 with a period) as that number plus an enclosed remainder | `demo_big_exponent_float_asin`, `_acos`, `_atan`, `_acot`, `_asec`, `_acsc`, and `_atan2`, each with the `_rational`, `_with_period`, `_with_period_rational`, `_pi`, and `_pi_rational` variants, in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_exponential` | arb ball arithmetic (`arb_exp`, `arb_expm1`), bracketing the result between neighbors with one more bit; integer cases exactly | `demo_big_exponent_float_exp`, `_exp_x_minus_1`, `_power_of_2_of_big_exponent_float`, `_power_of_2_x_minus_1`, `_power_of_10_of_big_exponent_float`, and `_power_of_10_x_minus_1`, and their `_rational` versions, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_hyp` | arb ball arithmetic (`arb_sinh`, `arb_cosh`, `arb_tanh`, `arb_coth`, `arb_sech`, `arb_csch`), bracketing the result between neighbors with one more bit; a tiny argument as its series' leading term plus an enclosed remainder, and tanh and coth of a large argument as ±1 plus an enclosed $\mp 2/(e^{2|x|} \pm 1)$; special values exact, with poles NaN | `demo_big_exponent_float_sinh`, `_cosh`, `_tanh`, `_coth`, `_sech`, `_csch`, and `_sinh_cosh`, and their `_rational` versions, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_ihyp` | arb ball arithmetic (`arb_asinh`, `arb_acosh`, and `arb_atanh`; acsch, asech, and acoth as asinh, acosh, and atanh of $1/x$), bracketing the result between neighbors with one more bit; asinh and atanh of a tiny argument, and acoth and acsch of a huge one, as the series' leading term plus an enclosed remainder; special values exact, with the pole of acsch at 0 and arguments outside the domain NaN | `demo_big_exponent_float_asinh`, `_acosh`, `_atanh`, `_acoth`, `_asech`, and `_acsch`, and their `_rational` versions, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_qroot` | exact integer arithmetic: $\lfloor (n 2^{kS}/d)^{1/k} \rfloor$ with `fmpz_root` and an exactness check, rounded with a sticky bit; for an order too large for that, arb's `arb_root_ui`, bracketing the result, with exact powers of 2 handled exactly; special values exact | `demo_big_exponent_float_sqrt_rational`, `_cbrt_rational`, `_reciprocal_sqrt_rational`, `_root_u_rational`, and `_root_s_rational`, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_qfused` | exact FLINT arithmetic: the products formed exactly with `arf_mul`; for a dyadic `Rational`, the sum rounded by `arf_add`; otherwise the sum formed exactly as a scaled `fmpq` and rounded by `arf_set_fmpq`, with a term more than $2^{22}$ binary orders of magnitude below the other replaced by a stand-in that rounds the same way; orderings from rounding down and up | `demo_big_exponent_float_add_mul_rational`, `_sub_mul_rational`, `_mul_add_mul_rational`, and `_mul_sub_mul_rational`, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_pow` | arb ball arithmetic (`arb_pow`), bracketing the result between neighbors with one more bit; the dyadic powers, which alone can be rounding breakpoints, computed exactly (powers of a power of 2 symbolically, and $|x|^{r/s}$ from exact $s$-th roots of the odd parts of $|x|$ with `fmpz_root`, for $s \le 64$ and $|r| \le 2^{16}$); special values exact, with $0^y$ NaN for a negative odd integer $y$ | `demo_big_exponent_float_pow`, `_powr`, `_pow_rational`, `_rational_pow`, `_rational_pow_rational`, `_unsigned_pow`, `_unsigned_pow_rational`, and `_unsigned_pow_unsigned`, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_logarithm` | arb ball arithmetic (`arb_log`, `arb_log1p`, with explicit series tails near 1 and for log(1 + x) at large x), bracketing the result between neighbors with one more bit; exact logarithms of powers of 2 and 10 directly | `demo_big_exponent_float_ln`, `_ln_1_plus_x`, `_log_base_2`, `_log_base_2_1_plus_x`, `_log_base_10`, `_log_base_10_1_plus_x`, `_log_base_power_of_2`, and `_log_base_power_of_2_1_plus_x`, `_ln_rational`, `_log_base_2_rational`, `_log_base_10_rational`, `_log_base_power_of_2_rational`, and `_ln_unsigned`, each in `_prec_round` and `_prec` forms (malachite-float) |
| `arf_logarithm_general` | arb ball arithmetic (quotients of `arb_log` or `arb_log1p` by the logarithm of the base, with explicit series tails as in `arf_logarithm`; for compound, `arb_pow_fmpz`, or `arb_expm1` of n log(1 + x)), bracketing the result between neighbors with one more bit; special values from `arf_div`; exact logarithms (common rational roots) directly | `demo_big_exponent_float_log_base`, `_log_base_rational`, `_log_base_1_plus_x`, `_log_base_big_exponent_float_base`, `_log_base_big_exponent_float_base_1_plus_x`, `_log_base_rational_base`, `_log_base_rational_base_1_plus_x`, `_log_base_rational_big_exponent_float_base`, `_log_base_rational_rational_base`, and `_compound`, each in `_prec_round` and `_prec` forms, plus a `_prec_round_in_domain` form of each logarithm whose inputs all have a real logarithm (malachite-float) |
| `arf_string_general` | exact fmpq arithmetic for moderate sizes, which decides every exact case and tie (a nearest tie in a base that is not a power of 2 may go either way, as in MPFR's `get_str`), and otherwise arb balls of doubling precision: the digits are the rounding of the value scaled by a power of the base, and a parsed string is rounded with `arf_set_round` | `demo_big_exponent_float_to_string`, `_to_string_base_non_power_of_2`, `_to_string_base_upper_non_power_of_2`, `_to_sci_with_options`, and `_from_sci_string_with_options_prec` (malachite-float) |
| `arf_trig` | arb ball arithmetic (`arb_sin`, `arb_cos`, `arb_tan`, `arb_cot`, `arb_sec`, `arb_csc`, and in half-turns `arb_sin_pi_fmpq`, `arb_cos_pi_fmpq`, `arb_tan_pi`, `arb_cot_pi`), bracketing the result between neighbors with one more bit; a tiny argument as its series' leading term plus an enclosed remainder; with a period, the angle in turns formed exactly (modular exponentiation for a huge argument), Niven's rational values exact, and poles NaN | `demo_big_exponent_float_sin`, `_cos`, `_tan`, `_cot`, `_sec`, `_csc`, and `_sin_cos`, each with the `_rational`, `_with_period`, `_with_period_rational`, `_pi`, and `_pi_rational` variants, in `_prec_round` and `_prec` forms (malachite-float) |
| `mag_set_ui` | `mag_set_ui` | `demo_mag_from_u64` (malachite-nz) |
| `mag_set_ui_lower` | `mag_set_ui_lower` | `demo_mag_from_u64_lower` (malachite-nz) |
| `mag_set_fmpz` | `mag_set_fmpz` | `demo_mag_from_natural` (malachite-nz) |
| `mag_get_fmpz` | `mag_get_fmpz` | `demo_mag_ceiling` (malachite-nz) |
| `mag_cmp` | `mag_cmp`, `mag_max`, and `mag_min` | `demo_mag_cmp`, `demo_mag_max`, and `demo_mag_min` (malachite-nz) |
| `mag_mul` | `mag_mul` | `demo_mag_mul` (malachite-nz) |
| `mag_mul_ui` | `mag_mul_ui` | `demo_mag_mul_u64` (malachite-nz) |
| `arf_gamma` | arb ball arithmetic (`arb_gamma`, `arb_rgamma`, `arb_gamma_fmpq`, and, for the logarithms, `arb_lgamma` and the reflection formula with `arb_sin_pi` or `arb_sin_pi_fmpq`; `arb_digamma`, whose sign also gives the zeros by bisection), bracketing the result between neighbors with one more bit; positive integers exactly, as $(n-1)!$ and $1/(n-1)!$; the logarithms' zeros at 1 and 2 and the sign of the gamma function exactly | `demo_big_exponent_float_gamma`, `_reciprocal_gamma`, `_ln_gamma`, `_ln_abs_gamma`, and `_digamma`, and their `_rational` versions, `_digamma_zero`, and `_gamma_extremum`, each in `_prec_round` and `_prec` forms (malachite-float), plus unit rows |
| `arith_bernoulli_number` | `arith_bernoulli_number` | `demo_rational_bernoulli_number` (malachite-q), plus unit rows |
| `arith_bernoulli_number_vec` | `arith_bernoulli_number_vec`; for the even prefix, every other entry from $B_2$ on | `demo_bernoulli_numbers_prefix` and `demo_even_bernoulli_numbers_prefix` (malachite-q), plus unit rows |
| `arith_bernoulli_number_denom` | `arith_bernoulli_number_denom` | `demo_natural_bernoulli_number_denominator` (malachite-nz), plus unit rows |
| `arith_bernoulli_polynomial` | `arith_bernoulli_polynomial` | `demo_rational_polynomial_bernoulli_polynomial` (malachite-q), plus unit rows |
| `arith_euler_number` | `arith_euler_number` | `demo_integer_euler_number` (malachite-nz), plus unit rows |
| `arith_euler_number_vec` | `arith_euler_number_vec` | `demo_integer_euler_numbers_prefix` (malachite-nz), plus unit rows |
| `arith_euler_polynomial` | `arith_euler_polynomial` | `demo_rational_polynomial_euler_polynomial` (malachite-q), plus unit rows |
| `mag_fast_addmul` | `mag_fast_addmul` | `demo_mag_add_mul_assign` (malachite-nz) |
| `mag_div_ui` | `mag_div_ui` | `demo_mag_div_u64` (malachite-nz) |
| `mag_sqrt` | `mag_sqrt` | `demo_mag_sqrt` (malachite-nz) |

The `arf_*` modes read `BigExponentFloat`s from Malachite's hexadecimal format exactly, whatever the
size of the exponent. Where MPFR is the reference, the oracle raises MPFR's exponent range to its
maximum, and lines whose exponents lie beyond even that are reduced exactly before the comparison
instead of being skipped: for example, a remainder is scaled by a power of 2, and a huge exponent
gap is reduced with `fmpz_powm`. The `mag_*` modes check Malachite's internal `Mag` type, the
counterpart of FLINT's `mag_t`.

The `sqrtmod` modes skip documented divergence windows, noted in comments in
`oracle/sqrtmod.c`;
all involve only composite moduli, where Malachite computes the mathematically expected value
and FLINT's behavior rests on undefined or wrapping operations.

## Azurite oracles

The Azurite modes are named after the `AzNat` operation they check, and each reads the output of
the `Natural` demos listed in `AZURITE_NATURAL_STAGES` in `src/main.rs`: the operators (`+`, `-`,
`*`, `/`, `%`, `^ 2`), `saturating_sub`, `pow`, `div_mod`/`div_rem`, `div_round`, `shr_round`
(unsigned and signed shift amounts), `gcd`, `coprime_with`, `mod_inverse`, `jacobi_symbol`,
`multi_crt`, `mod_power_of_2` and its `add`/`sub`/`mul`/`square` family, `floor_sqrt`, `sqrt_rem`,
`floor_root`, `checked_root`, `power_of_2`, `is_power_of_2`, `even`/`odd`,
`divisible_by_power_of_2`, `significant_bits`, `trailing_zeros`, `low_mask`, `limbs`,
`from_limbs_asc`, `to_digits_asc`, `from_string_base`, `from_str`, `to_string_base`, `cmp`,
`cmp_normalized`, `Natural::from`, `saturating_from`, and `wrapping_from`. The modes live in
`Azurite/Oracle/AzNat.lean` in the Azurite repository, with the line parsers in
`Azurite/Oracle/Parse.lean` and the mode table in `Azurite/Oracle/Main.lean`.

The `az_int_*` modes do the same for the `Integer` demos listed in `AZURITE_INTEGER_STAGES`,
following the "Malachite for Azurite Users: Integers" page: `+`, `-`, `*`, negation, the
Euclidean family (`div_euclidean`, `mod_euclidean`, `div_mod_euclidean`, Azurite's `/` and `%`),
the floor family (`div_mod`, `mod_op`), `div_exact`, `div_round`, `<<` and `>>` with unsigned and
signed amounts, `shr_round`, `pow`, `gcd`, `Natural::extended_gcd` (whose Bézout coefficients are
`Integer`s), `power_of_2`, `low_mask`, `is_power_of_2`, `even`/`odd`, `sign`, `significant_bits`,
`trailing_zeros`, `from_string_base`, `from_str`, `to_string`, `cmp` and `eq` against `Integer`,
`Natural`, and the machine integers, `Integer::from` from each of those, `from_sign_and_abs`,
`unsigned_abs`, and `wrapping_from`. They live in `Azurite/Oracle/AzInt.lean`. Malachite's
truncating `/` and `%` have no Azurite counterpart and are not checked.

The `az_zmod_pow2_*` modes check the `mod_power_of_2_*` demos listed in
`AZURITE_MOD_POWER_OF_2_STAGES` against Azurite's `AzZModPow2 k` residue type, following the
"Malachite for Azurite Users: Integers Modulo a Power of 2" page: `mod_power_of_2_add`, `_sub`,
`_mul`, `_square`, `_neg`, `_pow`, `_inverse` (including the "not invertible" lines), `_shl` and
`_shr` (spelled as shifts of the representative followed by reduction, since the type has no
shifts), `_is_reduced`, `eq_mod_power_of_2`, and `Integer::mod_power_of_2`. Each check first
requires the printed inputs to be reduced, the precondition Malachite asserts and the type's
invariant. They live in `Azurite/Oracle/AzZModPow2.lean`.

The `az_zmod_*` modes do the same for the general-modulus `mod_*` demos listed in
`AZURITE_MOD_STAGES` against `AzZMod m`, following the "Malachite for Azurite Users: Integers
Modulo a Natural" page: `mod_add`, `_sub`, `_mul`, `_square`, `_neg`, `_pow`, their
`_precomputed` variants (checked against the plain operations, since the precomputed data changes
nothing but speed), `_inverse`, `_shl`, `_shr`, `_is_reduced`, `eq_mod`, and `mod_div`, whose
quotient is not unique when the divisor is not a unit: the check is Malachite's documented
existence condition (`gcd(y, m)` divides `x`) and `q·y ≡ x` for the printed `q`. `mod_sqrt` has
no Azurite counterpart and is not checked. They live in `Azurite/Oracle/AzZMod.lean`.

The `az_rat_*` modes check the `Rational` demos of `malachite-q` listed in
`AZURITE_RATIONAL_STAGES` against `AzRat`, following the "Malachite for Azurite Users: Rationals"
page: the four field operations, negation, `abs`, `reciprocal`, `pow` with `u64` and `i64`
exponents, `<<` and `>>`, `floor` and `ceiling`, `Integer::rounding_from`, the base-2 and `u64`-base
logarithms (`ceiling_log_base` and `checked_log_base` derived from Azurite's floor and a power
comparison), `cmp` and `eq` against `Rational`, `Natural`, `Integer`, and the machine integers,
`sign`, the `from_naturals`/`from_integers`/`from_sign_and_naturals` constructors, `Rational::from`,
`to_string`, `from_str` (Malachite's grammar, with its `+` signs and nonzero denominator),
`from_sci_string` in any base, `to_sci`, `to_sci_with_options` (the `ToSciOptions` `Debug` text is
parsed into Azurite's `SciOptions`; `Exact` is Azurite's `toSciExact` predicate), `fmt_sci_valid`,
`length_after_point_in_small_base`, and the Bernoulli numbers (`bernoulli_number` against
`bernoulli`, `even_bernoulli_numbers_prefix` against `bernoulliEvens`, and
`bernoulli_numbers_prefix` against `bernoulliEvens` with the odd entries filled in). They live in `Azurite/Oracle/AzRat.lean`, and they run
with the other Azurite stages.

The `az_float_*` modes check the `Float` demos of `malachite-float` listed in
`AZURITE_FLOAT_STAGES` against `AzFloat`, following the "Malachite for Azurite Users: Floats"
page. Only the `_debug` demos are used, since they print every value in the exact hexadecimal
format with its precision (`0x1.8#2`), which both libraries read and write; the `_extreme` ones
drive the exponent-range emulation. `AzFloat` has an unbounded exponent and no overflow or
underflow, so Azurite's `Azurite/Oracle/MalachiteFloat.lean` implements Malachite's documented
exponent range from the "Overflow and underflow" rules of its operations (`clamp`), using the
`Ordering` of Azurite's rounded result to settle the `Nearest` tie at half the smallest positive
value. Azurite also has no `-0.0`, so a zero result is compared regardless of its sign, and the
sign of a zero input is read from the line where a check needs it (`sign`, `ComparableFloat`'s
equality and order). Covered: `+ - * /` with their `_prec`, `_round`, and `_prec_round` forms,
`square`, `sqrt`, `reciprocal_sqrt`, negation, `abs`, `<<`/`>>`, `power_of_2`, `set_prec(_round)`, the
classification predicates, `sign`, `is_power_of_2`, `get_exponent`, `get_prec`, `to_significand`,
`ulp`, the precision constants, `Float` and `ComparableFloat` comparison and equality, comparison
with `Natural` and `Integer`, `Float::try_from` and `from_*_prec(_round)` from `Natural`,
`Integer`, and `Rational`, and `Float::from` for unsigned machine integers. They live in
`Azurite/Oracle/AzFloat.lean`.

The complex types have one mode each, `az_complex_float` and `az_complex_big_exponent_float`, for
all the demos in the `AZURITE_COMPLEX_STAGES*` tables, and one more for comparisons,
`az_complex_float_comparison` and `az_complex_big_exponent_float_comparison`. A single reader
takes apart every shape of line, and a table for each type gives the arguments, the result's
shape, and Azurite's function for each operation: `+`, `-`, `*`, `/`, and `add_mul` and `sub_mul`
with a `GaussianRational`, squares, reciprocals, shifts, negation, conjugation, multiplication by
powers of i, changes of precision, conversions, absolute values, arguments, polar forms, square
roots, exponentials, logarithms, powers, and trigonometric and hyperbolic functions. Both parts of
each result are compared, with their precisions, `Ordering`s, and signs of zeros. Since there are
over a thousand demos, each is checked on fewer lines than those of the other types. To add an
operation, add a row to both tables in `Azurite/Oracle/AzComplexFloat.lean` and the demos to the
stages. Azurite has no counterpart of the sums, products, and dot products, the fused operations
with only complex operands, averages, rounding to integers, reciprocal square roots, logarithms to
other bases, or powers of 2 and 10, so those are not checked.

Where the two libraries' conventions differ, the oracle applies the adjustment the mapping page
"Malachite for Azurite Users: Naturals" documents rather than skipping the line: Malachite's
`Exact` rounding mode (which Azurite lacks) is checked as an exact division or shift, a negative
`shr_round` amount as a left shift, `multi_crt`'s `None` as a violated precondition of Garner's
algorithm, and Malachite's base-62 digit rule for `from_string_base` and `to_string_base` is
evaluated with Azurite's arithmetic since `AzNat`'s own string functions stop at base 36. For
`extended_gcd`, whose Bézout pair Azurite normalizes differently, the oracle checks the GCD, the
identity `s·x + t·y = g` in Azurite arithmetic, and the pair Malachite's documentation specifies.

## Adding an oracle

1. Write a Malachite demo that prints one line per case in a stable `input = output` format,
   and have the corresponding `test_*` function record its rows, in that format, with
   `oracle_row!` (see "Unit rows" above).
2. Add a mode file under `oracle/` that parses that format (one `run_*` entry point; declare it
   in `oracle/oracle.h` and add a row to the table in `oracle/main.c`),
   recomputes with FLINT, and returns 1 with a diagnostic on the first mismatch.
   Make the mode strict when its input holds one kind of line: treat any unrecognized nonempty
   line as an error, and fail an input in which nothing was checked (`require_some_lines`).
   Otherwise a change to the demo's output format makes every run pass without checking anything.
   The polynomial modes do this, and share `split_polynomial_scalar_line` and
   `fmpz_poly_set_str_malachite` from `oracle/util.c`.
3. Register the demo in `src/main.rs` with `check_demo_against_flint`; the unit-test rows need no
   registration.
4. Prove the harness can fail: corrupt one line of a demo's output (a
   `target/oracle-out/test-out-<worker>.txt` left by a run, or the output of the demo run by hand)
   and check that the oracle mode, run on that file, catches it.

For an Azurite oracle, step 2 is a `check*` function in `Azurite/Oracle/AzNat.lean` (or a new
file for another type) and a row in the `modes` table of `Azurite/Oracle/Main.lean`, written
against the parsers in `Azurite/Oracle/Parse.lean`; the strictness rule is built into the runner,
which errors on any unrecognized nonempty line and on an input in which nothing was checked. Step 3
is a row in one of the `AZURITE_*_STAGES` tables, and the unit rows are `oracle_row!` calls with
the backend `"azurite"`. Azurite is Apache-licensed and must not derive code from Malachite or the
LGPL libraries Malachite ports, so an oracle implements Malachite's *documented* behavior, never a
translation of its code.

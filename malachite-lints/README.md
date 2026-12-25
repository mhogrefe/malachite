# malachite-lints

Custom [Dylint](https://github.com/trailofbits/dylint) lints enforcing Malachite house
conventions. These replace the old `additional-lints.py`. All lints are deny-by-default, so any
hit fails the run.

This crate is not a member of the main workspace: it builds against a pinned nightly toolchain
(see `rust-toolchain`) because lints link against rustc internals, exactly like Clippy. The main
Malachite crates remain stable-Rust; nightly is needed only to build and run these lints.

## Running

One-time setup:

```sh
cargo install cargo-dylint dylint-link
```

Then, from any crate in the workspace (the library is registered in the root `Cargo.toml` under
`[workspace.metadata.dylint]`):

```sh
cargo dylint --all -- --all-targets --features bin_build
```

or run every crate at once with `bash additional-lints.sh` from the repo root, which is what
`build.sh` does.

Lint configuration lives in `dylint.toml` at the repo root.

Where a lint is described as applying to "a bignum", that means `Natural`, `Integer`, `Rational`,
`Float`, `BigExponentFloat`, `GaussianInteger`, and `GaussianRational`, unless the description
narrows it. `BigExponentFloat` is covered wherever `Float` is, with two kinds of exception: lints
about a `Float`'s stored precision (`use_round_variant`, and the `*_prec` constructors in
`use_named_constant`) have nothing to check on a type that stores none, and `BigExponentFloat`
has no `/` operator, so only the function forms of a division can be flagged on it.

## Using these lints in your own project

Most of these lints check usage of Malachite's public API, so they are also useful in downstream
code. The crate is not published to crates.io (a compiler-plugin dylib pinned to a specific
nightly has no use for dependency resolution); instead, point Dylint at this repository from your
own workspace's `Cargo.toml`:

```toml
[workspace.metadata.dylint]
libraries = [{ git = "https://github.com/mhogrefe/malachite", pattern = "malachite-lints" }]
```

Then, after the one-time `cargo install cargo-dylint dylint-link`, run `cargo dylint --all` in
your project. Notes:

- The lints are deny-by-default; suppress individual ones with
  `#[cfg_attr(dylint_lib = "malachite_lints", allow(lint_name))]` (see your crate's
  `[lints.rust] unexpected_cfgs` table for accepting the `dylint_lib` cfg).
- `long_lines` enforces Malachite's 100-column house style and is configured through a
  `dylint.toml` at your workspace root; if you don't want it, allow it at crate level with
  `#![cfg_attr(dylint_lib = "malachite_lints", allow(long_lines))]`.
- Most lints stand down in test-oriented code, for one of two reasons, and each lint's source says
  which applies by the helper it calls (`in_cross_check_code` or
  `in_performance_insensitive_code`). A **cross-check** lint rewrites a spelling that tests and
  demos write on purpose: property tests check a dedicated function against its spelled-out
  equivalent, and tests call the by-value, in-place, and rounding variants they are testing. These
  lints stand down under `tests/` and `bin_util/` directories and in test-harness builds, but not
  under `test_util/`: its reference implementations and helpers are shared by tests and
  benchmarks and are written like library code, and a reference stays independent of the code it
  checks by using a different algorithm, not a discouraged spelling. A **performance-only** lint
  (evaluating at compile time, inlining, avoiding an allocation) has nothing to protect in any
  test-oriented code, `test_util/` included. Lints that are purely about readability and structure, such as
  `let_tuple_underscore_to_field`, `collapse_adjacent_ifs`, `duplicate_const`,
  `factor_out_assignment`, `assign_then_returned`, and `use_split_into_chunks`, apply everywhere,
  as do `long_lines`, `collapse_adjacent_imports`, `bignum_literal_suffix`, `fully_qualified_path`,
  `redundant_crate_prefix`, and `iter_cloned_into_iter`. Doctests are linted in full, except the docs of conversions,
  constants, and comparisons.

## Lints

### `redundant_from_in_comparison`

Flags comparisons between a bignum type (`Natural`, `Integer`, `Rational`, `Float`,
`GaussianInteger`, or `GaussianRational`) and a value
converted from a primitive with `from`, such as `x >= Integer::from(prec)`. The bignum types
implement `PartialEq` and `PartialOrd` directly against the primitives, so the conversion (which
may allocate) is unnecessary: `x >= prec` means the same thing. The lint only fires when the
direct impl for the operands in their present order actually exists.

### `bignum_literal_suffix`

Flags an integer literal compared with a bignum, or used as the shift count of one, when it is not
a `u32` (or an `i32`, when negative): comparison operators, the
`eq`/`ne`/`partial_cmp`/`cmp`/`lt`/`le`/`gt`/`ge` methods and their `*_abs` counterparts,
`<<`/`>>` and their assignment forms, and the `shl_*`/`shr_*` method families. Every
primitive suffix compiles, and an unsuffixed literal silently picks the `i32` implementation, so
the convention needs enforcing. `u32`/`i32` is the fastest choice measured from first principles:
on 64-bit limbs every width takes the same single-limb path, while on 32-bit limbs a `u64`
comparand is wider than a limb and takes a limb loop (for `Float`, it even builds a `Natural`);
shift counts are converted to `u64` internally whatever their type. One convention for both
comparisons and shifts is easier to remember than two. Exempt: the comparison modules, the
`shl`/`shr` family, and the operator examples in the arithmetic module docs, all of which
exercise every primitive type on purpose. A literal too large for a `u32` (or, negated, too
negative for an `i32`) is left alone; a `BigExponentFloat` can be shifted by 2^32.

### `redundant_nearest`

Flags calls like `x.foo_prec_round(.., Nearest)` (in both method-call and associated-function
form) when a `foo_prec` shorthand exists on the same type. Exempt: the shorthand's own defining
delegation, everything inside trait impls (operators, `*Assign`, `LogBase`, ..., which delegate
via the explicit form by convention), and code under `tests/` or `bin_util/`, which exercises
both spellings on purpose.

### `use_abs_comparison`

Flags comparing a bignum's `abs()` (`Integer`, `Rational`, or `Float`) with the comparison
operators or the `eq`/`ne`/`partial_cmp`/`cmp`/`lt`/`le`/`gt`/`ge` methods, suggesting the
`EqAbs`/`PartialOrdAbs`/`OrdAbs` spellings: `c.le_abs(&1u32)` rather than `(&c).abs() <= 1u32`.
The `*_abs` comparisons read the sign bit and compare magnitudes in place, where `abs()` builds a
new bignum (or consumes the old one) only to discard its sign. Because the `*_abs` methods compare
the magnitudes of *both* operands, the rewrite is offered only when the other side is known to be
nonnegative: a nonnegative literal, an unsigned primitive, a `Natural`, or another `abs()`. The
suggestion is checked against the trait implementations, so it always compiles. The comparison
modules and their tests are exempt: they cross-check the two spellings against each other.

### `compare_with_power_of_2`

Flags comparing a bignum with `power_of_2(..)` — via the comparison operators, `cmp`,
`partial_cmp`, or the `*_abs` comparison methods. Materializing a power of 2 just to compare
against it is wasteful (for large powers it allocates a huge number); comparing the value's
exponent with the power is direct and cheap. The advice is type-specific: `Natural` has
`floor_log_base_2`, `ceiling_log_base_2`, and `checked_log_base_2`; an `Integer` can use them
through `unsigned_abs_ref()`; `Rational` additionally has the `_abs` variants; and for a `Float`,
`get_exponent()` gives 1 more than the floor of the log. Tests and demos are exempt: they compare against `power_of_2` on purpose, to cross-check the log functions
themselves. For the Gaussian types the advice is to check that the imaginary part is zero and
compare the real part's exponent.

### `mul_div_by_power_of_2`

Flags multiplying or dividing a bignum by `power_of_2(..)`, including the `*=` and `/=` forms:
shifting is more direct and cheaper, so `x << k` rather than `x * T::power_of_2(k)` and `x >> k`
rather than `x / T::power_of_2(k)`. Signed shifts accept negative counts (reversing direction),
so a signed `power_of_2` argument needs no special treatment. One case needs care, and gets its
own message: `Integer` division truncates while `>>` takes the floor, so dividing an `Integer`
converts to `shr_round` with `Down` (or `>>` if the floor is really what's wanted). Tests and demos
are exempt: they multiply by `power_of_2` on purpose, to cross-check the shift
operators themselves. `GaussianInteger` division is not flagged: it rounds to the nearest Gaussian
integer and has no right shift. The rounding forms are covered too: `n.div_round(T::power_of_2(k),
rm)` and `div_round_assign` on a `Natural` or `Integer` become `shr_round(k, rm)` and
`shr_round_assign(k, rm)`, with the same rounding mode.

### `hoist_shifts`

Flags a shifted operand inside a bignum multiplication, or a `Rational` or `GaussianRational`
division, when the shift
can be hoisted out of the operation: `(a << s) * b` is `(a * b) << s`, and the hoisted form
multiplies smaller values, shifting once at the end. Only exact rewrites are flagged: `Natural`
and `Integer` right shifts are floor divisions and their `/` truncates, so for them only `<<`
inside `*` qualifies; for `Rational` both shift directions commute with both `*` and `/` in
either operand, with the direction reversing when the shifted operand is a divisor. `Float` is
excluded, its shifts saturating at the exponent-range boundaries — `(a << s) * b` can overflow
to infinity where `(a * b) << s` is finite — and primitive integers are excluded because the
rewrite moves the point at which an overflow occurs.

### `long_lines`

Flags source lines longer than `max_line_length` characters (default 100), ignoring trailing
whitespace. `rustfmt` keeps code within the limit but cannot split long string literals or
Markdown constructs in doc comments; this catches those.

Each long line is attributed to the innermost item containing it — doc comments belong to the
item they document — so a line that genuinely cannot be shortened (a long Markdown table row or
link) is exempted by annotating that item:

```rust
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub mod mod_op;
```

`expect` rather than `allow` keeps exemptions from going stale: if the item no longer contains a
long line, the unfulfilled expectation is reported (and `additional-lints.sh` denies it). The
`cfg_attr` guard keeps normal builds from complaining about an unknown lint; the `dylint_lib` cfg
is declared in each crate's `[lints.rust] unexpected_cfgs` table.

Crate-level `//!` doc lines have no containing item (a crate-level `#![expect]` would exempt the
entire crate), so those few are listed in `dylint.toml` under `long_lines_exceptions`, with the
same staleness guarantee: an entry whose line is no longer too long is itself flagged.

### `use_named_constant`

Flags constructing one of the named bignum constants (`ZERO`, `ONE`, `TWO`, `NEGATIVE_ONE`,
`ONE_HALF`) the long way: `from` (or `const_from_unsigned`/`const_from_signed`) of a literal 0,
1, 2, or -1; `Rational::from_unsigneds(1, 2)` or `from_signeds(1, 2)`; or, for `Float`, the
dedicated constructors `one_prec`, `two_prec`, `negative_one_prec`, and `one_half_prec` with a
literal precision of 1. The named constant says what the value is at a glance and involves no
conversion. For `Float`, only precision-1 constructions are flagged: the named constants have
precision 1, so `Float::one_prec(p)` with any other `p` is not the same value-and-precision.
`BigExponentFloat`, which stores no precision, is covered too: `BigExponentFloat::from` of 0, 1,
2, or -1 is always its named constant.
Tests, demos, and test utilities are linted like library code, except under `conversion/`,
`basic/constants`, and `comparison/` directories (and the matching doctests), which exercise these
constructions on purpose.

### `fully_qualified_path`

Flags a path that names an item of a Malachite crate starting from the crate root, such as
`malachite_nz::natural::Natural::from(k)` or the type `malachite_q::Rational`, anywhere but in a
`use` item. House style is to import the item and refer to it by name. Only paths rooted at a
`malachite*` crate are flagged: `crate::` paths have legitimate uses (a module re-exporting a
platform constant under the same name cannot import it), and `std`/`core` paths are out of scope.
Paths written by macros are skipped. Applies everywhere, tests and doctests included.

### `redundant_crate_prefix`

Flags a path that reaches another crate through `crate::`, such as
`use crate::malachite_base::num::basic::traits::Zero;`. The prefix is not needed: the path
compiles only because the crate root declares `extern crate malachite_base;`, which puts the crate
at `crate::malachite_base` as well as under its own name. Write `malachite_base::...` instead. A
`use` item with a braced list is reported once. `crate::` paths to the crate's own items are not
flagged, even in the crate root where the prefix could be dropped. Applies everywhere.

### `runtime_literal_conversion`

Flags bignum conversions of integer literals that happen at runtime — `Natural::from(100u32)` and
the like, and `Rational::from_unsigneds`/`from_signeds` of two literals — as well as any
`const_from*` call outside a const context. A literal conversion can happen at compile time: use
`const_from*` (`Natural::const_from`; `const_from_unsigned`/`const_from_signed` for the other
types; `Rational::const_from_unsigneds`/`const_from_signeds` for fractions) inside a `const`
block or a named `const`. A bare `const_from*` call at runtime is itself flagged: it wastes the
intent of compile-time evaluation, and for the fraction constructors it is genuinely slower
(`const_from_unsigneds`' naive Euclidean gcd measures ~4x worse than `from_unsigneds` on
gcd-heavy inputs). `const fn` bodies count as const contexts. Literals 0, 1, 2, and -1 (and the
fraction (1, 2)) are `use_named_constant`'s territory, and literals that don't fit in a 32-bit
limb are skipped (`const_from*` takes a `Limb`, so they would not compile under `32_bit_limbs`).
`BigExponentFloat` is covered as the bignum types are: `BigExponentFloat::from(11u32)` becomes
`const { BigExponentFloat::const_from_unsigned(11) }`.

### `use_assign_variant`

Flags reassigning a bignum the result of a method on itself — `x = x.add_prec(y, p).0`,
`x = (&x).abs()`, `x = x.clone().neg()` — when an in-place `*_assign*` companion exists (inherent
`{name}_assign`/`_assign_ref`, or a `{Name}Assign` trait in `malachite-base`). The in-place form
avoids a needless move or clone of a potentially huge value. Operator forms (`x = &x * &y`) are
clippy's `assign_op_pattern` territory. The assign variants' own defining delegations are exempt.
A mutable binding that shadows an immutable one (`let mut t = t.abs();`) is exempt: the in-place
form would need a `let mut t = t;` rebind, which `rebind_then_assign` flags.

### `clone_with_ref_variant`

Flags cloning a bignum where a by-reference alternative exists: `x.clone().op(..)` when the
family has a receiver-by-reference sibling (`op_ref`, `op_ref_val`, `op_ref_ref`),
`y.op(x.clone(), ..)` when it has an argument-by-reference sibling (`op_val_ref`, `op_ref_ref`,
`op_assign_ref`), and `x.clone() * y` / `x += y.clone()` when the operator is implemented for
references. Cloning a bignum can copy an arbitrarily large value; the `_val`/`_ref` families and
the reference operator impls exist precisely to avoid that.

### `iter_cloned_into_iter`

Flags `xs.iter().cloned()` where `xs` is an owned array or `Vec` that is not needed afterwards,
and suggests `xs.into_iter()`, which moves the elements out instead of cloning each one. A
temporary, such as an array literal or a `vec![..]`, always qualifies, and its fix is
machine-applicable. A local qualifies only if nothing uses it later (including later iterations
of an enclosing loop or later calls of an enclosing closure) and nothing else in the same
statement mentions it, since such a mention may be a borrow that is still live at the move, as
in `println!("{:?} {}", xs, f(xs.iter().cloned()))`. Slices, references, fields, and indexed
places are never flagged. The lint applies everywhere, tests and doctests included: besides
avoiding the clones, `into_iter()` is the more direct spelling.

### `manual_rational_significant_bits`

Flags `x.numerator_ref().significant_bits() + x.denominator_ref().significant_bits()` (in either
order, and with the `to_numerator`/`to_denominator` accessors too) for a [`Rational`] `x`. That sum
is exactly what `Rational::significant_bits` returns, in constant time; write
`x.significant_bits()`.

### `redundant_from_in_literal_comparison`

Flags widening a primitive integer with `from` only to compare the result with an integer literal,
like `i64::from(x) <= 32`. Because `from` is an exact, value-preserving conversion, dropping it
leaves the comparison unchanged as long as the literal is representable in the source type:
`x <= 32` (the literal takes the source type). Fires for every comparison operator and either
operand order, but not when the literal is out of the source type's range (then the conversion is
load-bearing) or when the other operand is not a literal. Distinct from
`redundant_from_in_comparison`, which is about comparing a *bignum* with `Bignum::from(primitive)`.

### `use_split_in_half`

Flags calling both `upper_half()` and `lower_half()` on the same value within one function body:
`split_in_half()` produces both halves in one call, so the pair collapses into a single
destructuring, `let (hi, lo) = t.split_in_half()`. To keep the lint sound, it only considers
receivers that are immutable locals of non-mutable-reference type, whose value therefore cannot
change between the two calls, and it verifies that the methods resolve to malachite-base's
`SplitInHalf` trait. Calls inside macro expansions are ignored, which also spares macros that take
one half or the other per invocation.

### `widened_half`

Flags taking a half of a concrete unsigned value with `upper_half()`, `lower_half()`, or
`split_in_half()` only to convert it straight back to the value's own type: directly, as in
`u128::from(x.upper_half())` or `x.lower_half().into()`, or through a `let` whose bindings are
used only in such conversions (`let (a1, a0) = a.split_in_half();` followed only by
`u128::from(a1)` and `u128::from(a0)`). The narrowing and widening cancel out, so the half should
stay in the wide type: in malachite-base, `wide_upper_half`, `wide_lower_half`, and
`wide_split_in_half` return it there; elsewhere, a shift or `mod_power_of_2` by half the width
does. A binding with any other use (a narrow `wrapping_mul`, say) is left alone, as are
conversions to a different type and test code.

### `use_square`

Flags multiplying a bignum by itself (`&x * &x`) and raising one to the power of 2 (`x.pow(2)`,
`x.pow_assign(2)`): squaring has a dedicated, faster implementation — `square()`, `(&x).square()`,
or `square_assign()`. For `Float` and `BigExponentFloat`, the rounding multiplication functions
are flagged too: `x.mul_prec_ref_ref(&x, prec)` is `x.square_prec_ref(prec)`, and likewise for the
`mul_prec_round*`, `mul_round*`, and `*_assign` families. Those function forms are not flagged
inside a function with `square` in its name, which may be defining or checking squaring.

### `use_fused_mul`

Flags a product formed as a separate step from the addition or subtraction that consumes it, where a
fused operation exists: `x + y * z` and `x - y * z` (and the `+=`/`-=` forms) are `add_mul` and
`sub_mul`, and `x * y + z * w` and `x * y - z * w` are `mul_add_mul` and `mul_sub_mul`. When the
addend is also a factor, as in `x * y + x`, the advice is to factor it out instead. Covers the exact
bignums, including `GaussianInteger` and `GaussianRational`, and the `wrapping_*` compositions on
primitive integers. `Float` is excluded because its fused operations round once rather than twice, so
the choice is semantic; `BigExponentFloat` and the primitive floats because fusing saves nothing;
and the plain operators on primitive integers because the fused operations wrap where `+` panics.
Test code, const contexts, and the operations' own definitions are exempt.

### `use_fused_mul_shl`

Flags a product shifted left as a separate step from the addition or subtraction that consumes it,
where a fused operation exists: `x + ((y * z) << k)` and `x - ((y * z) << k)` (and the `+=`/`-=`
forms) are `add_mul_shl` and `sub_mul_shl`; `x.add_mul(y << k, z)` and `x.sub_mul(y << k, z)`, with
either factor shifted, are the same operations; and the modular chains, such as
`x.mod_power_of_2_add(y.mod_power_of_2_mul(z, p).mod_power_of_2_shl(k, p), p)`,
`x.mod_power_of_2_add_mul(y.mod_power_of_2_shl(k, p), z, p)`, and their `mod_add`/`mod_mul`/
`mod_shl` counterparts, are `mod_power_of_2_add_mul_shl` and `mod_add_mul_shl` (and likewise for
subtraction). The fused forms never materialize the shifted product; the power-of-2 forms multiply
only the bits that survive the shift, and the vector forms shift the scalar once rather than every
element. The shift amount must be unsigned and the modulus the same throughout, and the receiver's
type must implement the suggested trait, so `Natural` (which has no `SubMulShl`) is flagged only
for addition and primitive integers only for the modular forms. Test code and the operations' own
definitions are exempt.

### `use_cmp_product`

Flags comparing a product of two bignums with a third, or with another product: `a * b` against `c`
is `T::cmp_product(&a, &b, &c)`, `a * b` against `c * d` is `T::cmp_products(&a, &b, &c, &d)`, and
against `-c` or `-(c * d)` they are `cmp_product_neg` and `cmp_products_neg`. Covers the comparison
operators and the comparison methods, with the product on either side; every factor and the compared
value must have the same type, and the type must implement the suggested trait (`Natural`, `Integer`,
and `Rational` do). The functions usually decide without forming any product, and never reduce a
`Rational` product. Where the comparison is almost always too close for that to help, opt out with
`allow(use_cmp_product)`. Test code and the functions' own definitions are exempt.

### `use_parity`

Flags parity tests spelled the long way — `x % 2` or `x & 1` compared with 0 or 1 (with `% 2`
written as a literal or the `TWO` constant), or `divisible_by(2)` — for a `Natural`, an `Integer`,
or a primitive integer: use `even()` and `odd()`. The `% 2 == 1` / `!= 1` forms are skipped for
*signed* primitives, whose remainder can be `-1`, so `% 2` does not test oddness there; the
`== 0` / `!= 0` forms and every `& 1` form are safe for all integer types.

### `use_reciprocal`

Flags dividing `ONE` by a `Rational`, a `Float`, or a `GaussianRational` (`Float::ONE / x`): use
`reciprocal()`, `reciprocal_assign()`, or (for `Float`) the `reciprocal_prec*` family for a
specific output precision. Also flags dividing `ONE` by a `Float` or a `BigExponentFloat` with a
rounding division function: `BigExponentFloat::ONE.div_prec(x, prec)` is `x.reciprocal_prec(prec)`,
and likewise for the `div_prec_round*` and `div_round*` families. Those function forms are not
flagged inside a function with `reciprocal` in its name.

### `let_tuple_underscore_to_field`

Flags a `let` that destructures a tuple only to keep one field and discard the rest with `_` —
`let (x, _) = f();`, `let (_, o) = f();` — suggesting direct field access (`let x = f().0;`,
machine-applicable). Malachite functions pervasively return `(value, Ordering)` tuples; field
access is shorter and leaves the initializer as an expression that can be chained (`f().0.g().0`)
instead of forcing an intermediate binding. Tuples with two or more real bindings, `..` rest
patterns, and `ref` bindings are exempt.

### `assert_ordering_equal_prefer_exact`

Flags binding a `(value, Ordering)` result and then asserting the ordering is `Equal`
(`let (x, o) = f(..); assert_eq!(o, Equal);`) when the function has a `_round` sibling: call
`f_round(.., Exact)` and take `.0` instead. The `Exact` rounding mode *is* the assertion — it
panics if the result is not exactly representable — and it is also usually faster, since the
default `Nearest` does more work than the other modes.

### `rebind_then_assign`

Flags rebinding a local as mutable only to mutate it in place on the next line (`let mut t = t;
t.abs_assign();`) when the `*_assign*` method has a by-value companion: bind the by-value result
instead (`let mut t = t.abs();`), or declare the original binding `mut` and drop the rebind. Tests
and demos, which call the in-place variants they exercise, are exempt, as is the by-value variant's
own defining delegation.

### `assign_then_consumed_once`

Flags a freshly bound mutable bignum that is mutated in place by a single `*_assign*` call and
then moved exactly once (`let mut t = f(..).0; t.op_assign(y); g(t)`): thread the value through a
by-value variant in a chain instead (`g(f(..).0.op(y).0)`). This is the near-inverse of
`use_assign_variant`, which prefers the in-place form when a *persisted* variable is reassigned
its own result; the two do not overlap, because here the binding is fresh and consumed once. GMP,
FLINT, and MPFR's assembly-like bind-mutate-move shape reads naturally in C, but in Malachite
chaining is the idiom.

### `manual_float_from_primitive`

Flags constructing a [`Float`] from a primitive integer at exactly its own significant-bit
precision and discarding the ordering, like `Float::from_unsigned_prec(x, x.significant_bits()).0`
(with or without a `.max(1)` or `max(.., 1)` guard, and including the `_round` variants, whose
rounding mode is equally dead). That is an exact conversion — precisely `Float::from(x)`, which is
shorter and also handles `x == 0`, where the unguarded spelling panics on the zero precision. The
machine-applicable suggestion spells the type `Self` inside an `impl Float` so it does not trip
`use_self`. `BigExponentFloat`'s constructors of the same names are flagged in the same way.

### `manual_float_power_of_2`

Flags building a power of 2 as a [`Float`] or a [`BigExponentFloat`] the long way: converting a
power-of-2 literal (`Float::from_unsigned_prec(1u32, p).0`, `from_signed_prec`, and the `_round`
variants), or shifting such a value, `one_prec(p)`, `two_prec(p)`, `one_half_prec(p)`, or the
constants `ONE`, `TWO`, and `ONE_HALF` (`Float::from_unsigned_prec(1u32, 100).0 >> 1u32`). A
`Float` power of 2 is `Float::one_prec(p)`, `two_prec(p)`, or `one_half_prec(p)` when it is 1, 2, or
1/2 and `Float::power_of_2_prec(k, p).0` otherwise, and at precision 1 `ONE`, `TWO`, `ONE_HALF`, or `Float::power_of_2(k)`; a
`BigExponentFloat` has no precision, so it is `ONE`, `TWO`, `ONE_HALF`, or
`BigExponentFloat::power_of_2(k)`. A shift by a variable becomes an `i64` exponent, through
`i64::from` or `i64::exact_from`. The definitions of those constructors, and test code that
checks them against each other, are exempt.

### `manual_from_sign_and_abs`

Flags building a signed [`Integer`] as a magnitude and then conditionally negating it in place:

```rust,ignore
let mut a = Integer::from(nat);
if negative {
    a.neg_assign();
}
```

That is `Integer::from_sign_and_abs(!negative, nat)` (or `from_sign_and_abs_ref`) in one step,
without the `mut` binding. Does not fire when the condition reads the freshly built value itself
(then no `from_sign_and_abs` form exists).

### `redundant_prec_round_of_exact_constant`

Flags rounding one of the named [`Float`] constants that are exact at every precision (`ONE`,
`TWO`, `NEGATIVE_ONE`, `ONE_HALF` — the single-significant-bit values) to a precision, like
`Float::from_float_prec_round(Float::ONE, prec, rm)`, in all four `from_float_prec*` spellings
(by value or by reference). The rounding is a no-op: the rounding mode is dead and the ordering is
always `Equal`, so write the dedicated constructor, `(Float::one_prec(prec), Equal)`. The same
`BigExponentFloat` constants are flagged when converted to a `Float` with
`Float::from_big_exponent_float_prec*` (again `(Float::one_prec(prec), Equal)`), and when rounded
with `round_to_prec*`: a `BigExponentFloat` stores no precision, so the result is the constant
itself, `(BigExponentFloat::ONE, Equal)`.

### `redundant_shift_conversion`

Flags a shift whose amount is first converted to another integer type, as in
`x << i64::exact_from(n)`, when the shift already accepts the amount's own type (checked by
resolving the `Shl`/`Shr`/`ShlAssign`/`ShrAssign` impl). Shifting is implemented for every
primitive integer on the right, so the conversion buys nothing and only hides the amount.

Conversions that are load-bearing are left alone: converting a *signed* amount to an *unsigned*
type asserts that the amount is non-negative, and dropping it would silently reverse the shift,
because Malachite shifts the other way when the amount is negative (see the signed-shift idiom).
Among the conversions that are flagged, the conversion still panics on an out-of-range amount, so
keep it where that panic is the point.

### `compare_with_primitive`

Flags comparing a bignum with a named bignum constant (`ZERO`, `ONE`, `TWO`, `NEGATIVE_ONE`) or
with `Bignum::from(primitive)` in method position (`cmp`, `partial_cmp`, `eq`, `ne`), suggesting a
direct comparison against the primitive: `*x == 1u32`, `x.partial_cmp(&1u32).unwrap()`. The bignum
types implement `PartialEq`/`PartialOrd` against the primitives (a total order, since a bignum can
represent every primitive value), so neither a constant nor a conversion is needed. Unsigned
literals are preferred for nonnegative values. Operator-position `from` comparisons belong to
`redundant_from_in_comparison`; this covers the method forms and the named-constant comparisons.
The one exception is `cmp` against a `ZERO` constant, which is ceded to `use_sign` so that only
the better `sign()` suggestion fires. Unlike most lints, this one also applies to tests, demos,
and test utilities: a comparison with a bignum constant is never something a test exercises on
purpose. Only the `from(primitive)` method form keeps the test exemption, since comparison tests
cross-check `Bignum::from(x).cmp(&Bignum::from(y))` against `x.cmp(&y)` deliberately.

### `use_round_variant`

Flags `x.foo_prec_round(p, rm)` or `x.foo_prec(p)` when `x` is an immutable local whose `let`
initializer already pins its precision to that same expression `p` — the explicit precision is
redundant. Use the `foo_round(rm)` shorthand, or plain `foo()` when the `_prec` call's `Ordering`
is discarded with `.0` (`t.ln_prec(wp).0` becomes `t.ln()`, not `t.ln_round(Nearest).0`). Binary
operations (`x.mul_prec_round(y, p, rm)`) fire only when *every* `Float` operand is independently
precision-pinned, since the `_round` variants compute at the maximum of the operand precisions. The
lint tracks the binding through `.0`/tuple patterns and bails if any precision-source local is
reassigned or mutably borrowed before the use.

### `use_saturating_from`

Flags `T::exact_from(EXPR.max(0))` (and `0.max(EXPR)`) for an *unsigned* `T`: use
`T::saturating_from(EXPR)`. The `.max(0)` already commits to clamping the low end, so pairing it
with `exact_from`'s panic-on-overflow is inconsistent; `saturating_from` clamps both ends (its low
bound of 0 for an unsigned target is exactly what `.max(0)` does), and is equivalent whenever the
source cannot exceed `T`'s maximum. Only unsigned targets fire — signed `saturating_from` clamps
the low end to `MIN`, not 0, which would differ.

### `use_sign`

Flags `x.cmp(&0)` for a primitive integer (with any spelling of the zero literal), and
`x.cmp(&T::ZERO)` for a bignum type: use `x.sign()`. The `Sign` trait exists precisely for
comparing a value against zero, and `x.sign()` names the intent directly, while `x.cmp(&0)` makes
the reader check which operand is the zero. Functions named `sign` are exempt, since the `Sign`
implementations are the one place `cmp(&0)` belongs. `partial_cmp(&0u32)` is deliberately not
flagged: it returns an `Option` whose `None` arm (NaN) callers match on, which `sign` does not
model the same way. `compare_with_primitive` cedes `cmp(&T::ZERO)` to this lint, so that only the
better `sign()` suggestion fires.

### `use_determinant_sign`

Flags computing the determinant of a matrix only to find its sign, where the matrix type implements
`DeterminantSign` (`NaturalMatrix`, `IntegerMatrix`, `RationalMatrix`): `a.determinant().sign()`,
and the determinant compared with zero by an operator (`a.determinant() > 0u32`,
`a.determinant() == Integer::ZERO`, with the zero on either side) or by `cmp`, `partial_cmp`, `eq`,
`ne`, `lt`, `le`, `gt`, or `ge`. Both the method-call form and the path form
`Determinant::determinant(&a)` are caught. `determinant_sign` usually certifies the sign without
computing the determinant, which for an integer matrix can be enormous. A determinant bound to a
variable and used later is not flagged. Test code is exempt, since tests cross-check
`determinant_sign` against the sign of the determinant on purpose. `use_sign` and
`compare_with_primitive` defer to this lint when the value compared with zero is a determinant.

### `use_divisible_by`

Flags a remainder compared with zero for a primitive integer, `Natural`, or `Integer`: use
`x.divisible_by(b)` (or `!x.divisible_by(b)`). Divisor 2 is excluded and left to `use_parity`.

Both spellings of the remainder are caught, since every one of them vanishes exactly when `b`
divides `x`: the `%` operator and `x.rem_euclid(b)`. The comparison an assertion generates is
caught too — `assert_eq!(x % b, 0)`, `assert_ne!`, and their `debug_` forms — by recovering the
macro's arguments from the expansion, since the comparison it expands to no longer mentions the
remainder.

### `use_width_mask`

Flags `x % T::WIDTH` for a primitive integer: since a type's bit width is a power of two, this is
`x & T::WIDTH_MASK`, which is cheaper and states the bit-masking intent directly. `WIDTH_MASK` is a
`u64` like `WIDTH`, so there is no type mismatch. The `% WIDTH == 0` / `!= 0` forms are left to
`use_divisible_by`.

### `use_checked_log_base_2`

Flags an `if x.is_power_of_2() { .. }` whose body then takes `x.floor_log_base_2()` (or
`floor_log_base_2_abs()`) of the same receiver: `checked_log_base_2()` returns `Some(exact log)`
exactly when the value is a power of two, so `if let Some(e) = x.checked_log_base_2()` tests the
condition and produces the log in one call. Fires only for receivers that have `CheckedLogBase2` —
a primitive integer, a `Natural`, or a `Rational` (not `Integer` or `Float`).

### `missing_inline_on_delegator`

Flags a public function whose entire body is a single forwarding call — a thin delegator like
`fn foo(&self) -> T { self.inner.foo() }` — that lacks `#[inline]`. Trivial wrappers are not
inlined across crate boundaries without the attribute, defeating the point of the delegation.
Construction (a body that is just a `Ctor` call) is not delegation and is not flagged; functions
already carrying `#[inline]` (or `#[inline(never)]`) are left alone.

### `use_trailing_zeros`

Flags a loop that strips trailing zero bits one at a time — `while x.even() { x >>= 1; }`, with an
optional `counter += 1` — and suggests `x.trailing_zeros()`, which computes the same shift count
directly. The loop body may do the `x >>= 1` and at most one counter update on a different place;
anything else (a `let`, a second shift) bails.


### `use_bits`

Flags a `while` loop that walks the bits of an unsigned primitive or a `Natural` from the lowest up:
the condition is `x != 0` or `x > 0`, the body ends by shifting `x` right one bit (`x >>= 1` or
`x /= 2`), and every other use of `x` in the body reads its low bit (`x & 1`, `x % 2`, `odd()`,
`even()`, or `get_bit(0)`). Such a loop re-implements `bits()`, which says what it is doing:
`for bit in x.bits() { if bit { .. } .. }`. Signed primitives are not flagged, since an arithmetic
right shift never takes a negative value to zero.
### `use_exact_from`

Flags `T::try_from(x).unwrap()` for an integer target `T`: use `T::exact_from(x)`, Malachite's
idiom for a conversion that panics on an out-of-range value. The two are equivalent for integers,
since `try_from` fails exactly when the value is out of range. The integer-target guard leaves
`char`, `NonZero`, and other non-range `TryFrom` uses alone.

### `shift_of_one`

Flags shifting `1` or `T::ONE` left by an amount, where a named `malachite-base` helper reads at
the level of the operation: `(1 << n) - 1` builds a low-`n`-bit mask, so `T::low_mask(n)`;
`x & (1 << n) != 0` (or `== 0`) tests bit `n`, so `x.get_bit(n)` (or `!x.get_bit(n)`); and any
other `1 << n` is two-to-the-`n`, so `T::power_of_2(n)`. A *constant* shift amount is left alone
(`1 << 70` folds at compile time, but `power_of_2(70)` is a runtime call), as are const contexts (a
`const`/`static` item or a `const fn`), where the helpers — not being const fns — could not be
called anyway.

### `mul_div_by_power_of_2_literal`

Flags multiplying or dividing a primitive integer by a power-of-two literal (`x * 8`, `x / 16`, and
the `*=`/`/=` forms): use a shift. This is the primitive-integer companion of
`mul_div_by_power_of_2`, which covers the bignum `x * T::power_of_2(k)` spelling. Signed division
truncates toward zero while `>>` takes the floor, so a signed `/` converts to `shr_round(k, Down)`
(or plain `>>` when the floor is wanted). Unlike `*`, a shift does not detect value overflow — `<<`
drops the high bits where `*` would panic in a debug build — so `<<` is appropriate only where
overflow is already ruled out. `x.div_round(2, rm)` and `x.div_round_assign(2, rm)` (with any
power-of-two literal or `T::WIDTH`) are flagged as well, converting to `shr_round(1, rm)` and
`shr_round_assign(1, rm)`: both round the exact quotient the same way, so no `Down` caveat applies.

### `use_const_binding`

Flags an immutable `let` whose initializer is a *derived* compile-time constant — arithmetic, a
unary operation, or a cast that mentions at least one named constant, like
`let rnd_bit = Limb::WIDTH - 5;`. Such a value reads more clearly as a named `const`, which
announces that it is fixed at compile time, is computed once, and can be referred to by an
unambiguous `SCREAMING_SNAKE_CASE` name — and it lets other lints (such as `shift_of_one`, which
treats a constant shift amount specially) recognize the operand as constant without tracing the
`let` back to its initializer. Only *derived* constants are flagged: a bare literal is already
clear, and a bare path to an existing constant would just be a rename. Initializers that do not
evaluate at compile time are left alone, which also excludes anything depending on a generic
parameter, where a `const` item could not name it.

### `use_const_block`

Flags a *derived* compile-time constant that appears as a subexpression of a larger runtime
expression — arithmetic, a unary operation, a comparison, or a cast built from named constants, like
`RND_BIT + 1` in `msl >> (RND_BIT + 1)`, `Limb::ONE << RND_BIT` in `msl & (Limb::ONE << RND_BIT)`,
or `!SOME_FLAG` in a runtime condition. Such a constant island reads as if it were recomputed each
time; folding it to its value or wrapping it in a `const { .. }` block makes the compile-time
evaluation explicit and guaranteed. It is the subexpression companion of `use_const_binding` (which
covers a whole `let`). Only the *maximal* constant subexpression is flagged (the largest one whose
enclosing expression is not itself a constructible constant), and only when it is *derived* — built
from at least one named constant, not a bare literal computation the compiler folds anyway. A
subexpression that does not evaluate at compile time is left alone, as is one that mentions a local
— including a `bool` that short-circuiting makes constant-valued while it still names a runtime
operand (`SOME_CONST && n < THRESHOLD`), which could not be lifted into a `const { .. }` block.
Anything already inside a `const { .. }` block or a const context is skipped.

### `use_const_cast`

Flags a numeric conversion of a `const { .. }` block — either an `as` cast
(`const { (A - B) << 1 } as f64`) or a `from`/`exact_from`/`wrapping_from` call
(`u64::exact_from(const { Self::MAX_EXPONENT - 1 })`). The whole expression is a compile-time
constant, so the conversion should be an `as` cast *inside* the block:
`const { ((A - B) << 1) as f64 }` / `const { (Self::MAX_EXPONENT - 1) as u64 }`. Folding it in
evaluates the whole thing once, at compile time; for a value representable in the target type
— which a working conversion guarantees — the cast gives the same result. It complements
`use_const_block`, which wraps the constant argument in the first place: once the argument is a
`const { .. }` block, the conversion belongs inside it (`use_const_block` leaves it out because
`ConstEvalCtxt` does not fold `as` casts, so the block stops at the integer operand).

### `duplicate_const`

Flags a *derived* compile-time constant that is written out more than once with the same value —
whether as an inline `const { .. }` block (`const { Limb::WIDTH - 1 }`) or as a `const` item
(`const TWICE_WIDTH: u64 = Limb::WIDTH << 1;`) — anywhere in the crate. Repeating the same
computation invites drift and hides that the values are meant to be equal; a single named constant
(a `pub(crate)` associated constant on the relevant type, or a standalone `const`) states it once
and lets every site refer to it.

Only computed constants are considered — a binary/unary op or a cast — so bare literals, renames,
and array/struct/call constants are ignored. Instances are grouped by their source text *and* by
the `DefId`s of the `const`s they reference, so two `const { UPPER_LIMIT - 1 }` blocks whose
`UPPER_LIMIT` is a different (scope-local) constant are *not* merged: only genuinely identical
values are flagged. Because grouping is textual, the same value written two different ways
(`i64::WIDTH - 1` versus `Limb::WIDTH - 1`) is left alone — which is correct, since those two
differ on 32-bit platforms.

### `adjacent_vec_allocations`

Flags two or more consecutive `let` statements that each allocate a `Vec` of the same element type
with the `vec![x; n]` repeat form. Back-to-back buffer allocations can be a single allocation
divided with `split_at_mut`. The right shape for the fix varies:

- If all the buffers are scratch space, one `Vec` and `split_at_mut` suffice; the parent is
  dropped at the end of the function.
- If one buffer must end up owned — passed to `Natural::from_owned_limbs_asc`, say — make it the
  parent's prefix, `truncate` the parent to the result once the other pieces are no longer in use,
  and, if the value outlives the function, `shrink_to_fit` so it does not retain the scratch
  capacity.
- Buffers that an algorithm ping-pongs with `swap` can still share an allocation if they are only
  ever used as slices: swapping the slice *bindings* exchanges the references.

Occasionally separate allocations are genuinely right: if two of the buffers each end up owned, or
a swapped buffer must be surrendered to `from_owned_limbs_asc` without a copy, or a buffer needs
`Vec` operations like `remove`, merging would cost more than the saved allocation. Such sites
carry an `allow` with a comment saying why.

### `use_split_into_chunks`

Flags two or more consecutive `let` statements that each split a chunk of the same length off the
front of a slice with `split_at` (or `split_at_mut`), each splitting the remainder left by the one
before:

```rust,ignore
let (x_sum, scratch) = scratch.split_at_mut(c);
let (y_sum, scratch) = scratch.split_at_mut(c);
```

malachite-base's `split_into_chunks!` and `split_into_chunks_mut!` macros express this directly —
`split_into_chunks_mut!(scratch, c, [x_sum, y_sum], scratch);` — so that the reader sees uniform
chunks followed by whatever is left. The suggestion names the final remainder `_unused` when the
chain discarded it with `_`. A chain is not flagged if an intermediate remainder is used anywhere
else, if a chunk is bound `mut` or by reference, or if the lengths differ (the macros take one
length). It applies everywhere, since it is about readability.

## Tests

`cargo test` in this directory runs UI tests: `ui/main.rs` exercises `long_lines` (the basic
case, `dylint.toml` exceptions and their staleness, and `allow`/`expect` attribute exemptions and
their staleness), and the files under `examples/` (one per lint, run by `ui_examples`) exercise the
type-aware lints against real Malachite types.

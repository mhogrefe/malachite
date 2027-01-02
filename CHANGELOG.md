# Changelog

All Malachite crates are versioned in lockstep and released together, so this single file covers
the whole workspace. Within each release, entries are grouped by crate. Entries are added to the
Unreleased section as work lands; at release time the section is stamped with the version and
date. The 0.10.0 section was reconstructed retroactively; releases before 0.10.0 are only
documented by git history.

## Unreleased

### Breaking and behavioral changes

- The re-exports that kept the paths from before the 0.15.0 module split resolving are gone, as
  announced in 0.15.0. Each trait is now reachable only through the module that defines it:
  `malachite_base::num::arithmetic::traits` no longer re-exports the traits of `num::modular`,
  `num::number_theory`, `num::exponential`, `num::elliptic`, `num::trigonometric`,
  `num::hyperbolic`, and `num::linear_algebra`; the `malachite_base::polynomial` root no longer
  re-exports the traits of `polynomial::arithmetic`, `polynomial::modular`, `polynomial::series`,
  `polynomial::mod_polynomial`, and `polynomial::calculus`, or `ModPolynomialData` and
  `ModComposeModPolynomialData`; and malachite-q's `rational::arithmetic::traits` module, which held
  only the re-exports of `rational::number_theory::traits`, is removed.
- `IntegerMatrix::solve_bounds` now follows FLINT 3.7's `fmpz_mat_solve_bound`. The denominator
  bound is the smaller of the row and column Hadamard bounds of $A$, and the numerator bound is the
  column Hadamard bound times the largest column norm of $B$, both computed with a few bits of
  precision and rounded up. The old numerator bound used the smaller of the two Hadamard bounds,
  which does not always bound the numerators, so the new one can be larger. An empty $A$ now gives
  $(1, 1)$.
- `mod_sqrt` (`ModSqrt`), for the primitive unsigned types and `Natural`, now returns the root in
  $[0, m/2]$, the smaller of a root and its negation, as FLINT 3.7's `n_sqrtmod` does, and checks
  its result by squaring, so for a composite modulus it returns `None` instead of a value that is
  not a root.
- `Solve` for `IntegerMatrix`, on systems with more than 15 rows that are not square and
  nonsingular, now follows FLINT 3.7's `fmpz_mat_can_solve`: it solves the square system of the
  pivot rows and columns of an LU decomposition modulo a prime, and returns that system's
  denominator. The solution $X/d$ is unchanged, but $X$ and $d$ can now have a common factor there.
- `express_as_power` (`ExpressAsPower`) for a negative `Integer` now returns the largest possible
  odd exponent, as it already did for the signed primitive types, instead of the smallest odd prime
  one: `-512` gives $(-2, 9)$ rather than $(-8, 3)$. The root is therefore never itself a perfect
  power, except for $-1 = (-1)^3$.
- `Float::factorial_prec_round` and `Float::factorial_prec` now take $n$ as a `Natural` instead of a
  `u64`, and there are `factorial_prec_round_ref` and `factorial_prec_ref` for a `&Natural`. The
  results are the same.
- `Float::compound_prec_round` and the other `compound` functions now round correctly to nearest
  when the result lies strictly between half the smallest positive `Float` and the smallest
  positive `Float`: the result is then always the smallest positive `Float`, as in MPFR.
  Previously, such a result could be 0 or the smallest positive `Float` depending on the precision,
  because the port cut underflow against the real exponent range, where MPFR works in an extended
  range.
- `Float::sin_rational_prec_round`, `cos_rational_prec_round`, `sin_cos_rational_prec_round`,
  `tan_rational_prec_round`, and `cot_rational_prec_round`, and the functions based on them, no
  longer loop forever for a `Rational` whose absolute value is about $2^{2^{30}}$ or greater and
  which is within about $2^{-64}$ of a multiple of $\pi/2$.
- `increment_char` and `decrement_char`, in `chars::crement`, now take a `char` and return the next
  or previous `char` instead of modifying a `&mut char`, and both are `const`. `decrement_char`'s
  panic message for `'\u{0}'` is now "Cannot decrement char::MIN".
- `PrimitiveUnsigned` now has `PrimitiveRootPrime`, `ModDiscreteLog`, and
  `ModDiscreteLogPrecomputed` as supertraits, so a type implementing it must also implement them.
  It also now has as supertraits the recent number-theoretic and modular traits, from this
  release and the last, that every primitive unsigned type implements: `IsProbablePrime`, `IsStrongProbablePrime`, `IsLucasProbablePrime`,
  `Totient`, `MoebiusMu`, `IsSquarefree`, `Radical`, `SquarefreePart`, `DivisorSigma`,
  `CheckedDivisorSigma`, `Divisors`, `UnorderedDivisors`, `CheckedRamanujanTau`,
  `CheckedSumOfSquaresCount`, `Crt`, `ModSqrt`, `RisingFactorial`, `CheckedRisingFactorial`,
  `FallingFactorial`, `CheckedFallingFactorial`, and, for each primitive integer shift type,
  `ModShl`, `ModShlAssign`, `MulShrRound`, and `MulShrRoundAssign`, as well as `ModShr` and
  `ModShrAssign` for each primitive signed shift type.
- `exhaustive_rounding_modes` now generates `Floor`, `Ceiling`, `Down`, `Up`, `Nearest`, `Exact`,
  instead of `Down`, `Up`, `Floor`, `Ceiling`, `Nearest`, `Exact`, and `RoundingMode`'s order
  (`Ord`) now follows the same sequence, with `Floor` the least and `Exact` the greatest.
  `random_rounding_modes` draws from the same array, so for a given seed it now gives different
  modes, and so does every generator built on these.
- `exhaustive_orderings` now generates `Equal`, `Greater`, `Less`, instead of `Equal`, `Less`,
  `Greater`, matching the order of the signs of the exhaustive signed integer generators (zero,
  positive, negative). `random_orderings` draws from the same array, so for a given seed it now
  gives `Greater` where it gave `Less` and vice versa, and so does every generator built on these
  two.
- Three `Float` functions now return the zero their documentation specifies, where they returned
  the opposite sign:
  - `Rational - Float` gives $0.0$ when the difference is an exact cancellation (`1 - 1.0`), as
    documented and as `Float - Rational` does, instead of $-0.0$.
  - `Float::log_base_power_of_2_rational_prec[_round]` gives $0.0$ for $\log_{2^k} 1$ with negative
    $k$, as documented and as the `Float` version does, instead of $-0.0$.
  - `Float::atan2_with_period_rational_prec[_round]` with a period of 0 gives a zero with the sign
    of $y$ for every $x$, like the `Float` version; it gave $0.0$ except on its exact-case paths.
    The documentation now states this rule (it said $0.0$).
- `special_random_positive_finite_primitive_floats` now seeds its exponents from its `seed`
  argument; it used a fixed seed, so every seed gave the same sequence of exponents. Its output
  for `EXAMPLE_SEED` is unchanged, but the generators built on it with a derived seed
  (`special_random_finite_primitive_floats`, `special_random_primitive_floats`, and their positive,
  negative, and nonzero forms) now generate different values.
- `special_random_primitive_float_range` and `special_random_primitive_float_inclusive_range` no
  longer generate values outside the range when it contains subnormal floats other than the
  smallest binade: a subnormal value was scaled by $2^{s - e_{\min}}$, where $s$ is its
  sci-exponent and $e_{\min}$ the type's minimum exponent. For `f32` and the range
  $[2^{-140}, 2^{-139})$, every value was out of range. Their outputs for such ranges change.
- `GaussianRational` is now stored as a `GaussianInteger` numerator over a positive `Natural`
  denominator, $(u + vi)/w$ with $\gcd(u, v, w) = 1$, instead of as two `Rational`s. Its public
  `real` and `imaginary` fields are replaced by accessors:
  - `real()` and `imaginary()` compute the parts as `Rational`s, `into_real_and_imaginary()` takes
    them by value, and `from_real_and_imaginary()` builds a `GaussianRational` from them;
  - `numerator_ref()`, `denominator_ref()`, `into_numerator_and_denominator()`, and
    `from_numerator_and_denominator()` give the new representation directly; and
  - `mutate_numerator`, `mutate_denominator`, and `mutate_numerator_and_denominator` change it in
    place, as for `Rational`, reducing afterwards.

  Multiplication, division, and reciprocals reduce once with a single GCD chain instead of
  reducing each part, and squares, powers, and shifts need no GCD at all. `HeightRef` is no longer
  implemented, since the parts are no longer stored; `Height` is. The serde form changes from
  `{"real": ..., "imaginary": ...}` to `{"numerator": ..., "denominator": ...}`, with the
  numerator in `GaussianInteger`'s form, and deserialization rejects an unreduced value or a zero
  denominator.
- `Natural::approx_ln` is no longer public. It was the first estimate used by `floor_log_base`,
  `ceiling_log_base`, and `checked_log_base`, and remains so internally. For an approximate natural
  logarithm of a `Natural` `x`, use `Rational::from(&x).approx_log()`, which computes the same
  value.
- `ToLatex` and `ToTypst` for `char`, `&str`, and `String` change their output for a few characters.
  A control character other than whitespace is now shown by both as the visible text `\u{…}`, the
  escape Rust uses: `ToLatex` wrote it raw (so that NUL produced a literal NUL byte inside
  `\text{}`) and now gives `\text{\textbackslash{}u\{0\}}` for `'\0'`, and `ToTypst` wrote a string
  escape that Typst typesets as the invisible character itself, and now gives `"\\u{0}"`. `ToTypst`
  also writes vertical tab and form feed as spaces, as `ToLatex` does; tab, newline, and carriage
  return stay whitespace in both, as Typst's escapes and as LaTeX spaces. In `ToLatex`'s character
  table, three characters spelled with math-only macros but marked as text-mode are now written
  outside the `\text{}` group: U+025B ɛ (`\varepsilon`), U+0390 ΐ (`\acute{\ddot{\iota}}`), and
  U+03D2 ϒ (`\Upsilon`). And U+02D9 ˙ (dot above), which was spelled `\textperiodcentered` like
  U+00B7 · (middle dot), is now `\.{}`.

### malachite-base

- The `IsProbablePrime` trait, in `num::factorization::traits`, for the Baillie–PSW probable
  prime test. It is implemented for the primitive unsigned types; for those up to 64 bits wide,
  `is_probable_prime` decides primality exactly, as does the `u128` implementation below
  $3317044064679887385961981 \approx 2^{81.5}$.
- `IsPrime` for `u128`, which proves primality: inputs below $3317044064679887385961981$ are
  settled by strong probable prime tests, and larger ones by the $n - 1$ and $n + 1$ tests of
  Pocklington, Morrison, and Brillhart, Lehmer, and Selfridge, with the APR-CL test as the
  fallback, following FLINT 3.7's `fmpz_is_prime`. `PrimitiveUnsigned` now has `IsPrime` as a
  supertrait.
- `is_prime` on the primitive unsigned types follows FLINT 3.7's `n_is_prime`. It is about 1.5 to 3
  times faster than before on random inputs, and 2 to 5.5 times faster on primes.
- `factor` (`Factor`) on the primitive unsigned types follows FLINT 3.7's `n_factor`: trial
  division by all primes below $2^{16}$, which completes the factorization of a `u32`, then, for a
  `u64`, a primality test and Pollard–Brent rho ahead of the one-line method and SQUFOF; the old
  $p + 1$ stage is gone. It is about 6 to 17 times faster than before on random inputs, up to 34
  times faster on primes, and 1.8 to 6 times faster on products of two large primes.
- `Factor` for `u128`, following FLINT 3.7's `fmpz_factor` for inputs of at most two limbs: trial
  division by the primes below $2^{16}$; then, for a composite of at least $2^{64}$ that is not a
  perfect power, Pollard–Brent rho, elliptic curve factorization from 118 bits, and SQUFOF up to 72
  bits, with the self-initializing quadratic sieve, with single large primes and block Lanczos
  linear algebra, completing the factorization. `PrimitiveUnsigned` now has `Factor` as a
  supertrait, with factorizations that iterate over `(Self, u8)` pairs.
- The prime iterators of the `Primes` trait read the primes below $2^{20}$ from a precomputed
  table instead of sieving for them, and `primes()` no longer re-sieves from the start each time it
  passes a power of 2 below $2^{20}$. Generating the first 4,160 primes is about 4.5 times faster,
  and `primes().jump_after` to a point below $2^{20}$ no longer sieves at all.
- The `NextPrime`, `NextPrimeAssign`, `CheckedNextPrime`, `NextProbablePrime`,
  `NextProbablePrimeAssign`, and `CheckedNextProbablePrime` traits, in
  `num::factorization::traits`, for finding the smallest prime, or Baillie–PSW probable prime,
  greater than a number. They are implemented for the primitive unsigned types, following FLINT
  3.7's `n_nextprime`; the plain versions panic if the result is not representable, and the
  checked ones return `None`. `PrimitiveUnsigned` now has all six as supertraits.
- The `Totient`, `MoebiusMu`, `IsSquarefree`, `DivisorSigma`, and `CheckedDivisorSigma` traits, in
  `num::factorization::traits`, for Euler's totient function, the Möbius function, squarefreeness,
  and the divisor function $\sigma_k$ (the sum of the $k$th powers of the divisors). They are
  implemented for the primitive unsigned types, following FLINT 3.7's `n_euler_phi`,
  `n_moebius_mu`, and `n_is_squarefree`; `divisor_sigma` panics if the result is not representable,
  and `checked_divisor_sigma` returns `None`.
- The `Radical` and `SquarefreePart` traits, in `num::factorization::traits`, for the radical of a
  number (the product of its distinct prime factors) and its squarefree part (the squarefree $s$
  with $n = s m^2$), implemented for the primitive unsigned types. FLINT 3.7 has neither; following
  Azurite and Mathlib, the radical of 0 is 1 and the squarefree part of 0 is 0.
- The `Divisors`, `UnorderedDivisors`, `CheckedRamanujanTau`, and `CheckedSumOfSquaresCount`
  traits, in `num::factorization::traits`, for listing the divisors of a number (sorted, or as an
  iterator in an unspecified order), for the Ramanujan tau function $\tau(n)$, and for $r_k(n)$,
  the number of ways of writing $n$ as a sum of $k$ squares. They are implemented for the primitive
  unsigned types, following FLINT 3.7's `arith_divisors`, `arith_ramanujan_tau`, and
  `arith_sum_of_squares`. `checked_ramanujan_tau` returns a signed integer of the same width; it
  and `checked_sum_of_squares_count` work modulo $2^{128}$ or the width of the type, and confirm
  the result modulo 64-bit primes when needed, returning `None` exactly when it is not
  representable.
- The `RamanujanTauSeries` and `SumOfSquaresCountSeries` traits, in `polynomial::special::traits`,
  for the series $\Delta(q)$, whose coefficients are $\tau(n)$, and $\theta(q)^k$, whose
  coefficients are $r_k(n)$.
- The `ModDiscreteLog` and `ModDiscreteLogPrecomputed` traits, in `num::modular::traits`, for
  discrete logarithms modulo a number: `b.mod_discrete_log(a, m)` is the least $x \geq 0$ with
  $a^x \equiv b \pmod m$, or `None` if there is none, for any modulus and any base, invertible or
  not. They are implemented for the primitive unsigned types: the order of the base is found from
  the Carmichael function of $m$, and the logarithm by the Pohlig–Hellman method in the subgroup
  the base generates, with the baby-step giant-step search of FLINT 3.7's `n_discrete_log_bsgs`
  for each digit, so it is practical when the prime factors of the order are small.
  `ModDiscreteLogPrecomputed` reuses the factorizations for many logarithms modulo the same $m$.
- `PrimitiveRootPrime` for `u128`.
- `Named` for `Ordering`, whose `NAME` is `"Ordering"`.
- Random prime generators for the primitive unsigned types, in `num::random`:
  `random_unsigned_primes_with_bits` and `random_unsigned_probable_primes_with_bits`, which choose
  uniformly among the primes or probable primes with a given number of bits, and
  `random_unsigned_primes` and `random_unsigned_probable_primes`, which first choose the number of
  bits from a geometric distribution with a given mean. They draw random odd numbers with the
  chosen number of bits until one is prime, so that, unlike FLINT 3.7's `n_randprime`, which
  returns the next prime after a random number, every prime of a given size is equally likely.

- Corrected the complexity documentation of `exhaustive_chars`: its time per item is constant only
  on average, since a single call can skip up to about 850,000 code points.
- Corrected documentation of the random generators, found by formalizing their distributions in
  Azurite: the probability ratios of `geometric_random_signeds` and of the geometric range
  generators, the support of `geometric_random_nonzero_signeds`, the meaning of the unadjusted
  mean and the panic conditions of the signed geometric ranges, the swapped summaries and examples
  of `striped_random_signed_range` and `striped_random_signed_inclusive_range`, and the striped
  module documentation, which now gives the variance and excess kurtosis of striped integers in
  closed form and describes how signed ranges are generated. The documentation of the primitive
  float generators no longer claims that the positive and negative ones generate a zero, says that
  `random_nonzero_primitive_floats` generates `NaN`, and describes what the specified mean
  sci-exponent and mean precision of the `special_random_` float generators are the means of, with
  the panic condition on the mean precision corrected to "greater than 1".
- New `MinimalPolynomial` trait in malachite-base, implemented for `IntegerMatrix` and
  `NaturalMatrix`, by value or by reference, returning an `IntegerPolynomial`: the monic polynomial
  of least degree that annihilates the matrix. Like FLINT's `fmpz_mat_minpoly`, it is computed
  modulo word-sized primes by the Krylov method and recovered by the Chinese remainder theorem,
  stopping at a bound on the coefficients or once the result stops changing and passes an exact
  check. Unlike FLINT, the bound on the spectral radius uses the diagonal of $|A|^T|A|$, and a
  prime modulo which the degree drops is always detected; FLINT can return a different
  polynomial, which may not be monic, in these cases. In malachite-q, `RationalMatrix` implements
  it too, returning a `RationalPolynomial`, like FLINT's `fmpq_mat_minpoly`.
- New `ModMinimalPolynomial` trait in malachite-base, implemented for `UnsignedMatrix<T>`
  (returning an `UnsignedPolynomial<T>`) and `NaturalMatrix` (returning a `NaturalPolynomial`),
  by value or by reference: the minimal polynomial modulo a prime, by the Krylov method of FLINT's
  `nmod_mat_minpoly`, agreeing with `nmod_mat_minpoly` and `fmpz_mod_mat_minpoly`. It panics if the
  modulus is not prime.
- New `column_partition` and `checked_column_partition` methods of the `Matrix` trait, for every
  matrix type: the classes of equal columns, numbered from 0 in order of first appearance, and
  their number; the checked form returns `None` if there are more classes than a given maximum.
  Like FLINT's `fmpz_mat_col_partition`, whose `short_circuit` option corresponds to a maximum
  equal to the height, but with predictable labels: FLINT numbers the classes from 1 in an order
  that depends on a hash of the columns.
- New `Gram` and `ModGram` traits: the Gram matrix $AA^T$ of the rows of a matrix, for
  `IntegerMatrix` and `NaturalMatrix` (malachite-nz) and `RationalMatrix` (malachite-q), like
  FLINT's `fmpz_mat_gram`, and modulo $m$ for `UnsignedMatrix`.
- New `LllParams`, the parameters of LLL reduction, and the traits `LllReduce`,
  `LllReduceAssign`, `LllReduceAndTransform`, and `IsLllReduced`, and, for LLL reduction with
  removal, `LllReduceWithRemoval`, `LllReduceWithRemovalAssign`,
  `LllReduceWithRemovalAndTransform`, and `IsLllReducedWithRemoval`.
- New traits for LLL reduction of a basis given by its Gram matrix: `LllReduceGram`,
  `LllReduceGramAssign`, `LllReduceGramAndTransform`, and `IsLllReducedGram`, and, with removal,
  `LllReduceGramWithRemoval`, `LllReduceGramWithRemovalAssign`,
  `LllReduceGramWithRemovalAndTransform`, and `IsLllReducedGramWithRemoval`.
- Two new `Matrix` methods, implemented for `UnsignedMatrix`, `NaturalMatrix`, `IntegerMatrix`, and
  `RationalMatrix`: `max_bits`, which returns the number of significant bits of the largest element
  (by height, for rationals) and whether any element is negative, like FLINT's `fmpz_mat_max_bits`
  and as `Vector::max_bits` does for vectors; and `permute_rows`, which permutes the rows in place,
  like FLINT's `nmod_mat_permute_rows`.
- `ModAddMul`, `ModSubMul`, `ModPowerOf2AddMul`, and `ModPowerOf2SubMul`, and their `Assign` forms,
  for `UnsignedMatrix` with a matrix as the third argument: $C \pm AB$ modulo $m$ or $2^k$, like
  FLINT's `nmod_mat_addmul` and `nmod_mat_submul`.
- `ModSolveLowerTriangularRight` and `ModSolveUpperTriangularRight`, for solving $XL = B$ and
  $XU = B$ modulo $m$, implemented for `UnsignedMatrix`, like FLINT's `nmod_mat_solve_tril_right` and
  `nmod_mat_solve_triu_right`.
- `ModPleDecomposition`, implemented for `UnsignedMatrix`: a PLE decomposition modulo a prime, which
  reveals the rank profile matrix, like FLINT's `nmod_mat_ple`, choosing among the classical,
  delayed-reduction, Crout, and recursive algorithms by measured cutoffs.
- `ModNullspaceCompact` and `ModLeftNullspaceCompact`, implemented for `UnsignedMatrix`: the bases of
  the right and left nullspaces without their identity parts, like FLINT's
  `nmod_mat_ple_nullspace_compact` and `nmod_mat_ple_left_nullspace_compact`.
- `random_unsigned_matrices_with_rank_profile_mod`, random matrices with a given rank profile
  matrix, like FLINT's `nmod_mat_randrank_profile`.
- `random_lll_params`, random valid `LllParams`, like FLINT's `fmpz_lll_randtest`.
- The trait `Arg`, in `num::trigonometric::traits`, for the argument of a complex number.
- The trait `PolarForm`, in `num::trigonometric::traits`, for the absolute value and the argument of a
  complex number together.
- The traits `ProjectToRiemannSphere` and `ProjectToRiemannSphereAssign`, in
  `num::arithmetic::traits`, which replace every infinite complex number with the same one.
- The trait `FromPolarForm`, in `num::trigonometric::traits`, for the complex number with a given
  absolute value and argument.
- The trait `Cis`, in `num::trigonometric::traits`, for $e^{ix}=\cos x+i\sin x$.
- `LowerExp` and `UpperExp` for `BaseFmtWrapper` over the primitive integer types, so that
  `format!("{:e}", BaseFmtWrapper::new(x, base))` writes `x` in scientific notation in any base
  from 2 to 62, as `BaseFmtWrapper<&Natural>` already did: precision rounds to nearest with ties to
  even, `#` selects uppercase digits, and in bases 15 and up the exponent always has a `+`.
- The `Digamma` and `DigammaAssign` traits, in `num::gamma::traits`, for the digamma function.

### malachite-nz

- `is_power` (`IsPower`) and `express_as_power` (`ExpressAsPower`) for `Natural` and `Integer`
  follow GMP 6.3's `mpn_perfect_power_p`, which tests each prime exponent with a root computed
  modulo a power of 2, instead of computing a full root for each one. Following Azurite, they
  compare powers modulo a machine word first and test for squares separately; following FLINT, they
  reject a number as soon as a prime divides it exactly once, and stop trial division when the gcd
  of the exponents found is prime. Up to 4,096 bits, `is_power` is about 15 to 20 times faster
  than before on random inputs and 3 to 7 times faster on perfect powers, and `express_as_power` on
  a large perfect square can be over 20 times faster.
- `IsProbablePrime` for `Natural`, following FLINT's `fmpz_is_probabprime`.
- `IsPrime` for `Natural`, which proves primality following FLINT 3.7's `fmpz_is_prime`: trial
  division, a base-2 strong probable prime test, and the $n - 1$ and $n + 1$ tests, with
  elliptic curve primality proving (`EcppCertificate::prove`) as the fallback from 250 bits on
  and the Jacobi-sum APR-CL test below that and whenever ECPP finds no certificate.
- Elliptic curve primality certificates, following FLINT 3.7's `ecpp` module: `EcppCertificate`, a
  chain of `EcppStep`s, in `natural::factorization::ecpp`. `verify` checks a certificate for a
  given `Natural`, or one step; `Display` writes FLINT's certificate format and `to_pari_string`
  the `primecert` format of PARI/GP; and `FromStr` reads either. `EcppCertificate::prove`, a port
  of FLINT's prover running on one thread, produces them: it returns an `EcppProof`, which holds a
  certificate for a prime and otherwise says that the number is composite or that no proof was
  found.
- `Factor` for `Natural`, following FLINT 3.7's `fmpz_factor`: trial division by windows of primes
  while they yield factors, then a primality test, a perfect power test, and a search for factors
  of up to about a third of the bits with trial division and elliptic curve factorization, and
  finally the self-initializing quadratic sieve, with Pollard–Brent rho, elliptic curve
  factorization, and SQUFOF tried first on cofactors of at most 128 bits. Every factor is proven
  prime. The factorization is a `NaturalFactors`, in `natural::factorization::factor`, which
  iterates over `(Natural, u64)` pairs with the primes in ascending order and is displayed as
  `p^e×q×...`.
- `Natural::factor_smooth`, following FLINT 3.7's `fmpz_factor_smooth`, which looks for the prime
  factors of up to a given number of bits with trial division and elliptic curve factorization,
  returning the primes found and the composite part left over, if any.
- `Totient`, `MoebiusMu`, `IsSquarefree`, and `DivisorSigma` for `Natural`, following FLINT 3.7's
  `fmpz_euler_phi`, `fmpz_moebius_mu`, and `fmpz_divisor_sigma`, and the methods `totient`,
  `moebius_mu`, `is_squarefree`, and `divisor_sigma` on `NaturalFactors`, which compute the same
  functions from a factorization that is already known, following FLINT's `fmpz_factor_` versions.
- The `InverseTotient` trait, in `num::factorization::traits`, implemented for `Natural`, and the
  method `inverse_totient` on `NaturalFactors`: every $m$ with $\varphi(m) = n$, in ascending
  order, by the method of Contini, Croot, and Shparlinski, following Azurite's `inverseTotient`.
  FLINT 3.7 has no counterpart.
- `Radical` and `SquarefreePart` for `Natural`, and the methods `radical` and `squarefree_part` on
  `NaturalFactors`, which compute them from a factorization that is already known.
- `Divisors`, `UnorderedDivisors`, `RamanujanTau`, and `SumOfSquaresCount` for `Natural`, following
  FLINT 3.7's `arith_divisors`, `arith_ramanujan_tau`, and `arith_sum_of_squares`, and the methods
  `divisors`, `unordered_divisors`, and `ramanujan_tau` on `NaturalFactors`. `ramanujan_tau`
  returns an `Integer`.
- `RamanujanTauSeries` for `IntegerPolynomial` and `SumOfSquaresCountSeries` for
  `NaturalPolynomial`, following FLINT 3.7's `arith_ramanujan_tau_series` and
  `arith_sum_of_squares_vec`.
- `ModDiscreteLog` and `ModDiscreteLogPrecomputed` for `Natural`, with the same method as for the
  primitive unsigned types. FLINT 3.7 finds discrete logarithms only modulo a prime, with
  `fmpz_mod_discrete_log_pohlig_hellman`; these accept any modulus and base.
- Random prime generators for `Natural`s, in `natural::random`: `random_primes_with_bits`,
  `random_probable_primes_with_bits`, `random_primes`, and `random_probable_primes`, which work
  like the primitive unsigned versions, and `get_random_prime_with_bits` and
  `get_random_probable_prime_with_bits`, which generate a single prime from a source of random
  limbs. FLINT 3.7's `fmpz_randprime` returns the next prime after a random number instead, which
  favors primes that follow long gaps; these choose uniformly among the primes of a given size.
- `AddMul`, `SubMul`, `MulAddMul`, `MulSubMul`, and their `Assign` versions for `GaussianInteger`.
- `PolarComparableGaussianInteger` and `PolarComparableGaussianIntegerRef`, wrappers like
  `ComparableGaussianInteger` and `ComparableGaussianIntegerRef` that order Gaussian integers by
  norm and then by argument in $(-\pi, \pi]$, comparing arguments exactly without computing them.
  The primes of a `GaussianIntegerFactors` are in this order.
- `Factor` for `GaussianInteger`, which FLINT 3.7 does not have. The factorization is a
  `GaussianIntegerFactors`, in `gaussian_integer::factorization::factor`: a unit, given as the power
  of $i$ returned by `unit_i_pow`, and pairs of Gaussian primes in canonical unit form and their
  exponents, ordered by norm and then by argument, displayed like `-i×(1+i)^2×3×(2-i)`. The gcd of
  the parts is factored as a `Natural`, and the norm of the primitive part that remains, each of
  whose primes is split by the Hermite–Serret algorithm, with one divisibility test deciding which
  of the two Gaussian primes above it divides.
- `IsPrime` and `IsProbablePrime` for `GaussianInteger`, following FLINT 3.7's `fmpzi_is_prime`
  and `fmpzi_is_probabprime`: a Gaussian integer on an axis is prime when its absolute value is a
  prime congruent to 3 mod 4, and any other one when its norm is prime.
- `NextPrime`, `NextProbablePrime`, and their `Assign` variants for `Natural`, following FLINT 3.7's
  `fmpz_nextprime`: below the largest prime of 64 bits, the search of `n_nextprime`, and above it,
  the sieve of GMP 6.3's `mpz_nextprime`, with each candidate tested by `is_probable_prime`.
  `next_prime` proves its result with `is_prime`.
- Dividing by a one-limb number is faster for short dividends: the reciprocal of the divisor is now
  computed with a table lookup and Newton iteration rather than a two-limb division. On aarch64,
  the remainder of a 2- to 8-limb `Natural` modulo a one-limb `Natural` is about 1.5 to 2 times
  faster, and `Float` division and reciprocal at precisions up to 64 bits are about 1.3 to 2 times
  faster.
- The limb kernels under multiplication, squaring, division, and modular exponentiation of
  `Natural`s are faster: adding or subtracting a multiple of one limb slice to or from another
  handles four limbs at a time with two carry chains, and basecase squaring works in place, without
  scratch space. The multiplication and squaring thresholds are retuned to match, and
  multiplication of two `Natural`s of equal length now switches to the FFT at the measured
  crossover (429 limbs on 64-bit) rather than at 1000 limbs. On aarch64,
  basecase squaring is about 2 to 4 times faster at 2 to 4 limbs and 1.15 to 1.4 times faster at 8
  to 32 limbs, and `mod_pow` with an odd modulus of 256 to 3000 bits is about 1.15 to 1.7 times
  faster.
- `mod_pow` with base 2 and an odd modulus uses a dedicated algorithm, following GMP 6.3's
  `mpn_2powm`, that doubles instead of multiplying. Together with the faster kernels, it is about
  1.35 to 2 times faster than before for moduli of 256 to 3000 bits; this also speeds up the
  probable prime and primality tests, which start with a base-2 strong probable prime test.
- New `IntegerMatrix::solve_p_adic`: solves $AX = B$ for a nonsingular square $A$ modulo a power
  $M$ of a prime by Dixon's $p$-adic lifting, returning $X$ as a `NaturalMatrix` with elements in
  $[0, M)$ and $M$ as a `Natural`, with $M$ large enough for `RationalMatrix::reconstruct` to
  recover the rational solution, or `None` if $A$ is singular. Like FLINT's `fmpz_mat_solve_dixon`,
  with the same prime and modulus.
- New `IntegerMatrix::hadamard` and `IntegerMatrix::is_hadamard`: a Hadamard matrix of a given
  order, from Paley's constructions and Sylvester's doubling, or `None` if the construction does
  not reach that order, and a test of whether a matrix is a Hadamard matrix. Like FLINT's
  `fmpz_mat_hadamard` and `fmpz_mat_is_hadamard`, with the same matrices: the fields of prime-power
  order are defined by the same Conway polynomials, from a copy of FLINT's table.
- New random generators of the structured `IntegerMatrix`es used to test lattice reduction, like
  FLINT's `fmpz_mat_randintrel`, `fmpz_mat_randsimdioph`, `fmpz_mat_randntrulike`,
  `fmpz_mat_randntrulike2`, and `fmpz_mat_randajtai`: `random_integer_relation_matrices`,
  `random_simultaneous_diophantine_matrices`, `random_ntru_like_matrices`,
  `random_lower_ntru_like_matrices`, and `random_ajtai_matrices`.
- New `random_integer_matrices_with_rank_and_up_to_bits`, like
  `random_integer_matrices_with_rank` but with nonzero elements of at most, rather than exactly,
  the given number of bits.
- `random_integer_matrices_with_determinant` now accepts any determinant; it was limited to
  determinants whose absolute value fits in a `u64`.
- LLL reduction of the rows of an `IntegerMatrix`: `LllReduce`, `LllReduceAssign`, and
  `LllReduceAndTransform`, like FLINT's `fmpz_lll`, with linearly dependent rows giving zero rows
  first; `IsLllReduced`, like `fmpz_lll_is_reduced`; and
  `IntegerMatrix::lll_reduce_original_assign`, which gives the same basis as FLINT's
  `fmpz_mat_lll_original`; and `IntegerMatrix::lll_reduce_storjohann_assign`, which gives the
  same basis as FLINT's `fmpz_mat_lll_storjohann` but computes Storjohann's modulus exactly, so it
  also works when the Gram determinants are too large for a double, where FLINT's fails.
  `IntegerMatrix::lll_reduce_storjohann_ulll_assign`, like FLINT's `fmpz_lll_storjohann_ulll`,
  applies the same algorithm to truncated copies of a matrix with large elements first.
  `LllReduce` tries FLINT's double-precision L² strategies first, as `fmpz_lll` does, then its
  multiprecision L² strategy `fmpz_lll_mpf`, accepting a result only if it is confirmed to be
  reduced (for the multiprecision strategy, first by FLINT's certificate
  `fmpz_lll_is_reduced_mpfr` at the working precision), and in the rare cases where all of these fail finishes the reduction exactly. Like FLINT, it
  works on a packed copy of rows with small elements, and reduces a matrix whose elements have more
  than 250 bits by ULLL, reducing copies truncated to 250 bits first.
  When the elements are large enough for it to pay off, `IsLllReduced` first tries FLINT's
  double-precision certificate `fmpz_lll_is_reduced_d`, with directed rounding emulated exactly and
  the conversion of wide elements accounted for, and decides exactly only when it is inconclusive.
- LLL reduction with removal of the rows of an `IntegerMatrix`: `LllReduceWithRemoval`,
  `LllReduceWithRemovalAssign`, and `LllReduceWithRemovalAndTransform`, like FLINT's
  `fmpz_lll_with_removal`, which also give the number of rows to keep: the first rows are
  reduced, and the remaining rows have squared Gram–Schmidt lengths greater than a bound. Unlike
  FLINT's, that number is always as small as possible. `IsLllReducedWithRemoval`, like
  `fmpz_mat_is_reduced_with_removal`, checks the same conditions exactly. The reduction uses
  FLINT's floating-point strategies with removal and its removal certificates,
  `fmpz_lll_is_reduced_d_with_removal` and `fmpz_lll_is_reduced_mpfr_with_removal`, extended to
  find the smallest number of rows to keep.
- LLL reduction of a basis given by its Gram matrix, an `IntegerMatrix` that must be symmetric
  and positive semidefinite: `LllReduceGram`, `LllReduceGramAssign`, and
  `LllReduceGramAndTransform`, like FLINT's `fmpz_lll` with the `GRAM` representation, which give
  the Gram matrix $UGU^T$ of a reduced basis, with the zero vectors of linearly dependent input
  first; the removal forms `LllReduceGramWithRemoval`, `LllReduceGramWithRemovalAssign`, and
  `LllReduceGramWithRemovalAndTransform`, like `fmpz_lll_with_removal`; and the tests
  `IsLllReducedGram` and `IsLllReducedGramWithRemoval`, like `fmpz_mat_is_reduced_gram` and
  `fmpz_mat_is_reduced_gram_with_removal`. The reduction uses FLINT's double-precision and
  multiprecision L² strategies for Gram matrices, accepting a result only if it is confirmed to be
  reduced, and finishes exactly when they fail. Unlike FLINT's, it undoes a failed floating-point
  run, which can leave the Gram matrix inconsistent with the transformation matrix, and it reduces
  linearly dependent vectors, on which FLINT's `fmpz_lll` aborts. `IsLllReducedGram` first tries
  FLINT's double-precision Cholesky certificate when it is likely to pay off.
- `ModAddMul`, `ModSubMul`, `ModPowerOf2AddMul`, and `ModPowerOf2SubMul`, and their `Assign` forms,
  for `NaturalMatrix` with a matrix as the third argument: $C \pm AB$ modulo $m$ or $2^k$, like
  FLINT's `fmpz_mod_mat_submul`.
- `ModSolveLowerTriangularRight` and `ModSolveUpperTriangularRight` for `NaturalMatrix`.
- `ModPleDecomposition`, `ModNullspaceCompact`, and `ModLeftNullspaceCompact` for `NaturalMatrix`.
- Fixed the product of two `GaussianInteger`s, and the square of one, when every part involved is
  $-2^{63}$: the imaginary part was $-2^{127}$ rather than $2^{127}$, or, with overflow checks, the
  operation panicked.
- `LowerExp` and `UpperExp` for `Integer`, which previously had neither, so `{:e}` and `{:E}` now
  work on an `Integer` as they do on the primitive signed types, and for `BaseFmtWrapper<&Integer>`,
  for scientific notation in bases 2 through 62.
- `limbs_add_to_out`, `limbs_add_limb_to_out`, `limbs_sub_greater_to_out`, `limbs_sub_limb_to_out`,
  `limbs_mul_greater_to_out`, `limbs_mul_greater_to_out_scratch_len`, `limbs_square_to_out`,
  `limbs_square_to_out_scratch_len`, `limbs_div_mod_to_out`, `limbs_div_limb_to_out_mod`,
  `limbs_div_exact_to_out_ref_ref`, `limbs_gcd_limb`, `limbs_gcd_reduced`, `limbs_sqrt_rem_to_out`,
  and `limbs_cmp` are now `pub` (and doc-hidden), so that programs that keep limbs in their own
  memory can do arithmetic on them, and compare them, without first copying them to a `Natural`.

### malachite-q

- `RationalMatrix::hilbert`, the Hilbert matrix of any shape, like FLINT's
  `fmpq_mat_hilbert_matrix`.
- Division of a `RationalMatrix` by a `Rational`, `Div` and `DivAssign`, like FLINT's
  `fmpq_mat_scalar_div_fmpz`, `_si`, and `_ui`.
- `RationalMatrix::to_numerators_and_denominators` and `into_numerators_and_denominators`, which
  split a matrix into a matrix of numerators and a matrix of denominators, one for each element,
  like FLINT's `fmpq_mat_get_fmpz_mat_entrywise`.
- `RationalMatrix::mod_natural`, which reduces every element modulo a `Natural`, like FLINT's
  `fmpq_mat_get_fmpz_mat_mod_fmpz`, returning `None` if some denominator is not invertible.
- `AddMul`, `SubMul`, `MulAddMul`, `MulSubMul`, and their `Assign` versions for `GaussianRational`.
- `PolarComparableGaussianRational` and `PolarComparableGaussianRationalRef`, wrappers like
  `ComparableGaussianRational` that order Gaussian rationals by absolute value and then by argument
  in $(-\pi, \pi]$, as `PolarComparableGaussianInteger` orders Gaussian integers.

### malachite-float

- Complex floating-point numbers: `ComplexFloat`, whose real and imaginary parts are `Float`s, and
  `ComplexBigExponentFloat`, whose parts are `BigExponentFloat`s. They can be tested for equality
  with each other and with every real and complex numeric type, and the wrappers
  `ComparableComplexFloat` and `ComparableComplexBigExponentFloat`, with their `Ref` versions,
  provide `Eq`, `Hash`, and a lexicographic `Ord`.
  They can be converted exactly to and from the same types, with `From` or `TryFrom`; a conversion
  to a real type fails unless the imaginary part is zero. `ImaginaryFrom` makes a purely imaginary
  value from a real one, and `from_gaussian_integer_prec_round`,
  `from_gaussian_rational_prec_round`, `ComplexFloat::from_complex_big_exponent_float_prec_round`,
  and their variants round each part to its own precision with its own rounding mode.
  They are written like `1.5-2.0i`, leaving out a part that is a positive zero, and read back with
  `FromStr` and `FromStringBase`; `ToStringBase`, the binary, octal, and hexadecimal formats,
  `ToLatex`, `ToTypst`, and serde are also supported.
  Exhaustive, random, and striped random generators are in the `exhaustive` and `random` submodules
  of `complex_float` and `complex_big_exponent_float`: all values, finite values, and values whose
  imaginary or real part is zero.
- `BigExponentFloat::pow_prec_round` and the related functions no longer panic or take an extremely
  long time when the exponent is so close to 0 that the result is extremely close to 1: for example,
  $2^y$ with $y=2^{-10^{22}}$.
- `Float::sin_prec_round`, `Float::cos_prec_round`, and the related functions, including those of
  `BigExponentFloat`, no longer run forever if the result is tiny and also extremely close to a
  number with few bits: for example, for $\cos x$, when $x$ is $\pi/2+2^{-104}$ rounded to 300 bits.
- `gamma_rational_prec_round`, `ln_gamma_rational_prec_round`, and the related functions, for
  `Float`s and `BigExponentFloat`s, no longer run forever at precisions above about 100,000 bits.
- `BigExponentFloat::atan2_prec_round` and the related functions no longer take an extremely long
  time, and a lot of memory, when $y/x$ is tiny and can be represented exactly but $x$ is not a
  power of 2: for example, when $y=15\cdot 2^{-10^{11}}$ and $x=3$.
- `Float::champernowne_constant_base_prec_round` and the related functions, including those of
  `BigExponentFloat`, no longer take an extremely long time if the base is one more than a large
  power of 2: for example, when the base is $2^{32}+1$, the precision is 80, and the rounding mode
  is `Floor`.
- The hypotenuse with `Rational` arguments. `Float::hypot_rational_prec_round` and
  `hypot_rational_prec` compute $\sqrt{x^2+y^2}$ for two `Rational`s, and
  `Float::hypot_float_rational_prec_round`, `hypot_float_rational_prec`, and
  `hypot_float_rational_round`, with their in-place forms and `Hypot<Rational>` and
  `HypotAssign<Rational>` for `Float`, compute it for a `Float` and a `Rational`.
  `BigExponentFloat` has `hypot_rational_prec_round`, `hypot_rational_prec`,
  `hypot_big_exponent_float_rational_prec_round`, and `hypot_big_exponent_float_rational_prec`.
  All are correctly rounded. A float far above or far below the `Rational` is never converted to a
  `Rational`, so an extreme exponent costs no more than a moderate one.
- The compound function of a `Rational`. `Float::compound_rational_prec_round` and
  `compound_rational_prec`, and the `BigExponentFloat` functions of the same names, compute
  $(1+x)^n$ for a `Rational` $x$ and an `i64` $n$, correctly rounded, with the special values of
  `compound_prec_round`.
- `PartialOrdAbs` and `EqAbs` for `ComplexFloat` and `ComplexBigExponentFloat`, against themselves,
  each other, and every real and complex numeric type, in both directions. The comparisons are
  exact, and their cost does not depend on the exponents. A value with an infinite part is infinite,
  even if its other part is NaN. The `Comparable` wrappers also implement `OrdAbs`.
- `PolarComparableComplexFloat` and `PolarComparableComplexBigExponentFloat`, with their `Ref`
  versions: wrappers that order complex floats by absolute value and then by argument, computed
  exactly. The signs of zeros are taken into account, as by the C function `atan2`.
- Exact arithmetic for `ComplexFloat` and `ComplexBigExponentFloat`: `Neg`, `Conjugate`, `MulI`,
  `DivI`, and `MulIPow`, with their in-place forms, and `Shl` and `Shr` by every primitive integer
  type, which multiply and divide by powers of 2. `CanonicalUnitIPow` and
  `CanonicalizeGaussianUnit` bring all four rotations of any value, special values and signed zeros
  included, to the same one. `CanonicalizeUnit`, `IsUnit`, and `IsPowerOf2` are also implemented.
- Addition and subtraction of `ComplexFloat`s and of `ComplexBigExponentFloat`s. The operators act on
  the parts as they do on `Float`s and `BigExponentFloat`s, so they are exact for the latter.
  `add_prec_round`, `add_prec`, `add_round`, and their `sub` and in-place counterparts, take a
  precision and a rounding mode for each part and return an `Ordering` for each part.
  (`ComplexBigExponentFloat` has no `add_round` or `sub_round`.) `ComplexFloat` also has
  `shl_round`, `shl_prec_round`, `shl_prec`, and their `shr` and in-place counterparts.
- Addition and subtraction of a `ComplexFloat` or a `ComplexBigExponentFloat` and a
  `GaussianRational`, which cannot generally be converted to a complex float exactly. Each part is
  rounded only once. Both types have `add_gaussian_rational_prec_round`,
  `add_gaussian_rational_prec`, and their `sub` and in-place counterparts; `ComplexFloat` also has
  `add_gaussian_rational_round`, `sub_gaussian_rational_round`, and operators with the
  `GaussianRational` on either side. These give each part of the result the precision of the same
  part of the `ComplexFloat`, or that of its other part if that part is zero.
- Multiplication and squaring of `ComplexFloat`s and `ComplexBigExponentFloat`s, and multiplication
  by `GaussianRational`s, with operators and the same families of functions as addition, such as
  `mul_prec_round` and `square_prec`. Each part of the result is rounded only once. When no precision
  is given, both parts of a `ComplexFloat` product have the maximum precision of all of the parts of
  the `ComplexFloat` inputs. Infinities are handled as in Annex G of the C99 standard.
- The absolute value and squared absolute value of `ComplexFloat`s and `ComplexBigExponentFloat`s,
  each a real number rounded only once: `abs_prec_round`, `abs_squared_prec_round`, and the other
  members of those families. `ComplexFloat` also implements `Abs`, `AbsAssign`, `AbsSquared`, and
  `AbsSquaredAssign`, and `ComplexBigExponentFloat`, whose squared absolute values are exact,
  implements the last two.
- Reciprocals and division of `ComplexFloat`s and `ComplexBigExponentFloat`s, including division by
  and of `GaussianRational`s: `reciprocal_prec_round`, `div_prec_round`,
  `div_gaussian_rational_prec_round`, `gaussian_rational_div_prec_round`, and the other members of
  those families. Each part of the result is rounded only once. `ComplexFloat` also has the operators,
  `Reciprocal`, and `ReciprocalAssign`. Infinities and division by zero are handled as in Annex G of
  the C99 standard, except that dividing a `ComplexBigExponentFloat` by zero gives NaN, as it does for
  `BigExponentFloat`s.
- The argument of `ComplexFloat`s and `ComplexBigExponentFloat`s, in radians (`arg_prec_round`), in
  $u$ths of a turn (`arg_with_period_prec_round`), or in half-turns (`arg_pi_prec_round`), and the
  other members of those families. `ComplexFloat` also implements `Arg`.
- The polar form of `ComplexFloat`s and `ComplexBigExponentFloat`s, the absolute value and the argument
  together, each with its own precision and rounding mode: `polar_form_prec_round`,
  `polar_form_with_period_prec_round`, `polar_form_pi_prec_round`, and the other members of those
  families. `ComplexFloat` also implements `PolarForm`.
- `ComplexFloat`s and `ComplexBigExponentFloat`s from their polar form, with the argument in radians, in
  $u$ths of a turn, or in half-turns: `from_polar_form_prec_round`,
  `from_polar_form_with_period_prec_round`, `from_polar_form_pi_prec_round`, and the other members of
  those families. Each part of the result is rounded only once. `ComplexFloat` also implements
  `FromPolarForm`. The special cases are those of the exponential function in Annex G of the C99
  standard.
- Sums (`sum_prec_round`), dot products (`dot_prec_round`), and the fused operations `add_mul`,
  `sub_mul`, `mul_add_mul`, and `mul_sub_mul` (`add_mul_prec_round` and so on) of `ComplexFloat`s and
  `ComplexBigExponentFloat`s, and the other members of those families, including `Sum` and the traits
  of the fused operations. Each part of the result is rounded only once.
- `add_mul`, `sub_mul`, `mul_add_mul`, and `mul_sub_mul` of `ComplexFloat`s and
  `ComplexBigExponentFloat`s where the last factor is a `GaussianRational`, which is not rounded
  first: `add_mul_gaussian_rational_prec_round` and so on, and the other members of those families.
  Each part of the result is rounded only once. For `ComplexFloat`, the traits also accept a
  `GaussianRational`.
- Averages of `ComplexFloat`s and `ComplexBigExponentFloat`s: `average_prec_round` and the other
  members of its family, `Average`, and `AverageAssign`.
- `round_to_integer_prec_round`, `fractional_part_prec_round`,
  `integer_and_fractional_parts_prec_round`, and the other members of their families, for
  `ComplexFloat`s and `ComplexBigExponentFloat`s. They act on each part separately.
- `PowerOf2<u64>` and `PowerOf2<i64>` for `ComplexFloat` and `ComplexBigExponentFloat`.
- The square root of `ComplexFloat`s and `ComplexBigExponentFloat`s: `sqrt_prec_round` and the other
  members of its family. Each part of the result is rounded only once. `ComplexFloat` also implements
  `Sqrt` and `SqrtAssign`. The special cases are those of the C99 standard.
- The exponential of `ComplexFloat`s and `ComplexBigExponentFloat`s: `exp_prec_round` and the other
  members of its family. Each part of the result is rounded only once. `ComplexFloat` also implements
  `Exp` and `ExpAssign`. The special cases are those of the C99 standard.
- `exp_x_minus_1_prec_round` and the other members of its family for `ComplexFloat`s and
  `ComplexBigExponentFloat`s. Each part of the result is rounded only once, and the real part is
  accurate even where it is close to 0. `ComplexFloat` also implements `ExpXMinus1` and
  `ExpXMinus1Assign`.
- The natural logarithm of `ComplexFloat`s and `ComplexBigExponentFloat`s, and the logarithm of 1 +
  x: `ln_prec_round`, `ln_1_plus_x_prec_round`, and the other members of their families. Each part
  of the result is rounded only once. `ComplexFloat` also implements `Ln`, `Ln1PlusX`, and their
  in-place versions. The special cases of the logarithm are those of the C99 standard.
- The sine, cosine, hyperbolic sine, and hyperbolic cosine of `ComplexFloat`s and
  `ComplexBigExponentFloat`s, `sin_prec_round`, `cos_prec_round`, `sinh_prec_round`,
  `cosh_prec_round`, and the other members of their families, and `sin_cos_prec_round` and
  `sinh_cosh_prec_round`, which compute two functions together. There are versions that take a
  `GaussianRational`. Each part of a result is rounded only once. `ComplexFloat` also implements
  `Sin`, `Cos`, `SinCos`, `Sinh`, `Cosh`, `SinhCosh`, and their in-place versions. The special cases
  are those of the C99 standard.
- The tangent and hyperbolic tangent of `ComplexFloat`s and `ComplexBigExponentFloat`s:
  `tan_prec_round`, `tanh_prec_round`, and the other members of their families, including versions
  that take a `GaussianRational`. Each part of the result is rounded only once, even close to a
  pole, or where the result is extremely close to 1. `ComplexFloat` also implements `Tan`, `Tanh`,
  and their in-place versions. The special cases are those of the C17 standard.
- The secant, cosecant, cotangent, and their hyperbolic counterparts, of `ComplexFloat`s and
  `ComplexBigExponentFloat`s: `sec_prec_round`, `csc_prec_round`, `cot_prec_round`,
  `sech_prec_round`, `csch_prec_round`, `coth_prec_round`, and the other members of their families,
  including versions that take a `GaussianRational`. Each part of the result is rounded only once.
  `ComplexFloat` also implements `Sec`, `Csc`, `Cot`, `Sech`, `Csch`, `Coth`, and their in-place
  versions.
- The principal cube root and $n$th root of `ComplexFloat`s and `ComplexBigExponentFloat`s, and
  $(1+x)^n$: `cbrt_prec_round`, `root_u_prec_round`, `root_s_prec_round`, `compound_prec_round`, and
  the other members of their families, including versions that take a `GaussianRational`. Each part
  of the result is rounded only once. `ComplexFloat` also implements `Cbrt`, `Root`, `Compound`, and
  their in-place versions.
- The inverse sine, cosine, and tangent of `ComplexFloat`s and `ComplexBigExponentFloat`s:
  `asin_prec_round`, `acos_prec_round`, `atan_prec_round`, and the other members of their families,
  including versions that take a `GaussianRational`. Each part of the result is rounded only once,
  and signed zeros determine the sides of the branch cuts. `ComplexFloat` also implements `Asin`,
  `Acos`, `Atan`, and their in-place versions.
- The inverse hyperbolic sine, cosine, and tangent of `ComplexFloat`s and
  `ComplexBigExponentFloat`s: `asinh_prec_round`, `acosh_prec_round`, `atanh_prec_round`, and the
  other members of their families, including versions that take a `GaussianRational`. Each part of
  the result is rounded only once, and signed zeros determine the sides of the branch cuts.
  `ComplexFloat` also implements `Asinh`, `Acosh`, `Atanh`, and their in-place versions.
- The inverse secant, cosecant, and cotangent, and the inverse hyperbolic ones, of `ComplexFloat`s
  and `ComplexBigExponentFloat`s: `asec_prec_round`, `acsc_prec_round`, `acot_prec_round`,
  `asech_prec_round`, `acsch_prec_round`, `acoth_prec_round`, and the other members of their
  families, including versions that take a `GaussianRational`. Each part of the result is rounded
  only once. `ComplexFloat` also implements `Asec`, `Acsc`, `Acot`, `Asech`, `Acsch`, `Acoth`, and
  their in-place versions.
- $e^{ix}$ for a real $x$, as a `ComplexFloat` or a `ComplexBigExponentFloat`: `cis_prec_round`,
  `cis_pi_prec_round` for $e^{\pi ix}$, `cis_with_period_prec_round` for $e^{2\pi ix/u}$, and the
  other members of their families, including versions that take a `Rational`. `ComplexFloat` also
  implements `Cis`.
- Every branch of the Lambert $W$ function of `ComplexFloat`s and `ComplexBigExponentFloat`s:
  `lambert_w_prec_round` and the other members of its family, including versions that take a
  `GaussianRational`. The branch can be any `Integer`, each part of the result is rounded only once,
  and signed zeros determine the sides of the branch cuts. `ComplexFloat` also implements the new
  traits `LambertW` and `LambertWAssign`.
- The arithmetic-geometric mean of `ComplexFloat`s and `ComplexBigExponentFloat`s: `agm_prec_round`
  and the other members of its family, including versions that take two `GaussianRational`s. Of the
  two square roots of the product, the one closer to the arithmetic mean is used in each step. Each
  part of the result is rounded only once, and is accurate even if it is extremely small.
  `ComplexFloat` also implements `Agm` and `AgmAssign`.
- The Wright omega function of `ComplexFloat`s and `ComplexBigExponentFloat`s:
  `wright_omega_prec_round` and the other members of its family, including versions that take a
  `GaussianRational`. Each part of the result is rounded only once, and is accurate even if it is
  extremely small. `ComplexFloat` also implements `WrightOmega` and `WrightOmegaAssign`.
- The gamma function of `ComplexFloat`s and `ComplexBigExponentFloat`s: `gamma_prec_round` and the
  other members of its family, including versions that take a `GaussianRational`. Each part is
  correctly rounded, even if it is extremely small or extremely close to a number with few bits.
  `ComplexFloat` also implements `Gamma` and `GammaAssign`.
- The reciprocal gamma function of `ComplexFloat`s and `ComplexBigExponentFloat`s, and the logarithm
  of their gamma function: `reciprocal_gamma_prec_round`, `ln_gamma_prec_round`, and the other
  members of their families, including versions that take a `GaussianRational`. Each part is
  correctly rounded, even if it is extremely small or extremely close to a number with few bits.
  `ln_gamma` is the branch that is analytic except on the nonpositive real axis, not the principal
  logarithm of the gamma function. `ComplexFloat` also implements `ReciprocalGamma`, `LnGamma`, and
  their `Assign` versions. `ln_abs_gamma_prec_round` and the other members of its family compute only
  the real part, $\ln|\Gamma(x)|$, and return a `Float` or a `BigExponentFloat`.
- The digamma function of `ComplexFloat`s and `ComplexBigExponentFloat`s: `digamma_prec_round` and the
  other members of its family, including versions that take a `GaussianRational`. Each part of the
  result is rounded only once. `ComplexFloat` also implements `Digamma` and `DigammaAssign`.
- The beta function of `ComplexFloat`s and `ComplexBigExponentFloat`s: `beta_prec_round` and the other
  members of its family, including versions that take one or two `GaussianRational`s. Each part of the
  result is rounded only once. `ComplexFloat` also implements `Beta` and `BetaAssign`.
- The logarithm of the beta function of `ComplexFloat`s and `ComplexBigExponentFloat`s:
  `ln_beta_prec_round` and the other members of its family, including versions that take one or two
  `GaussianRational`s. It is the combination of the logarithms of the gamma function that `ln_gamma`
  computes, not the principal logarithm of the beta function. Each part of the result is rounded
  only once. `ComplexFloat` also implements `LnBeta` and `LnBetaAssign`. `ln_abs_beta_prec_round`
  and the other members of its family compute only the real part, $\ln|\mathrm{B}(x,y)|$, and return
  a `Float` or a `BigExponentFloat`.
- The Gudermannian function of `ComplexFloat`s and `ComplexBigExponentFloat`s and its inverse:
  `gudermannian_prec_round`, `inverse_gudermannian_prec_round`, and the other members of their
  families, including versions that take a `GaussianRational`. Each part of the result is rounded
  only once, and signed zeros determine the sides of the branch cuts. `ComplexFloat` also implements
  `Gudermannian`, `InverseGudermannian`, and their in-place versions.
- The tree function of `ComplexFloat`s and `ComplexBigExponentFloat`s: `tree_t_prec_round` and the
  other members of its family, including versions that take a `GaussianRational`. The branch can be
  any `Integer`. `ComplexFloat` also implements the new traits `TreeT` and `TreeTAssign`.
- Powers of `ComplexFloat`s and `ComplexBigExponentFloat`s with exponents of the same type:
  `pow_prec_round` and the other members of its family, for the principal value of $x^y$. Each part
  of the result is rounded only once, and signed zeros determine the side of the branch cut.
  `ComplexFloat` also implements `Pow<ComplexFloat>` and `PowAssign<ComplexFloat>`.
- Powers of complex floats with `GaussianRational` bases or exponents: `pow_gaussian_rational_prec_round`,
  `gaussian_rational_pow_prec_round`, `gaussian_rational_pow_gaussian_rational_prec_round`, and the
  other members of their families. The `GaussianRational`s are not rounded first, so each part of
  the result is rounded only once. `ComplexFloat` also implements `Pow<GaussianRational>` and
  `PowAssign<GaussianRational>`.
- Integer powers of `ComplexFloat`s and `ComplexBigExponentFloat`s: `pow_u_prec_round`,
  `pow_s_prec_round`, and `pow_integer_prec_round`, which take a `u64`, an `i64`, and an `Integer`,
  and the other members of their families. Each part of the result is rounded only once, even if the
  parts of the base have very different sizes. `ComplexFloat` also implements `Pow` and `PowAssign`
  for all three types. For `ComplexBigExponentFloat`, `Pow<u64>` is implemented, and it is exact.
- The product of any number of `ComplexFloat`s or `ComplexBigExponentFloat`s: `product_prec_round`,
  `product_prec`, and, for `ComplexFloat`, `product_round`. Each part of the result is rounded only
  once. Both types also implement `Product`, which is exact for `ComplexBigExponentFloat`.
- The reciprocal of the square root of a `ComplexFloat`, a `ComplexBigExponentFloat`, or a
  `GaussianRational`: `reciprocal_sqrt_prec_round`, `reciprocal_sqrt_gaussian_rational_prec_round`,
  and the other members of their families. Each part of the result is rounded only once.
  `ComplexFloat` also implements `ReciprocalSqrt` and `ReciprocalSqrtAssign`.
- Powers of 2 and 10 whose exponents are `ComplexFloat`s, `ComplexBigExponentFloat`s, or
  `GaussianRational`s: `ComplexFloat::power_of_2_of_complex_float_prec_round`,
  `ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`,
  `power_of_2_gaussian_rational_prec_round`, the corresponding functions for 10, and the other
  members of their families. Each part of the result is rounded only once. `ComplexFloat` also
  implements `PowerOf2` and `PowerOf10` for `ComplexFloat` exponents, and their in-place versions.
- $2^x-1$ and $10^x-1$ for `ComplexFloat`s, `ComplexBigExponentFloat`s, and `GaussianRational`s:
  `power_of_2_x_minus_1_prec_round`, `power_of_10_x_minus_1_prec_round`,
  `power_of_2_x_minus_1_gaussian_rational_prec_round`,
  `power_of_10_x_minus_1_gaussian_rational_prec_round`, and the other members of their families.
  Each part of the result is rounded only once, and the real part is accurate even if the power is
  close to 1. `ComplexFloat` also implements `PowerOf2XMinus1`, `PowerOf10XMinus1`, and their
  in-place versions.
- $u^x-1$ for a `u64` $u$, where $x$ is a `Float`, a `BigExponentFloat`, or a `Rational`:
  `unsigned_pow_x_minus_1_prec_round`, `unsigned_pow_x_minus_1_rational_prec_round`, and the other
  members of their families, along with `primitive_float_unsigned_pow_x_minus_1` and
  `primitive_float_unsigned_pow_x_minus_1_rational`. The result is accurate even if $x$ is close to
  0.
- $u^x$ and $u^x-1$ for a `u64` $u$, where $x$ is a `ComplexFloat`, a `ComplexBigExponentFloat`, or
  a `GaussianRational`: `unsigned_pow_prec_round`, `unsigned_pow_x_minus_1_prec_round`,
  `unsigned_pow_gaussian_rational_prec_round`, `unsigned_pow_x_minus_1_gaussian_rational_prec_round`,
  and the other members of their families. Each part of the result is rounded only once, and the real
  part of $u^x-1$ is accurate even if the power is close to 1.
- Logarithms of `ComplexFloat`s and `ComplexBigExponentFloat`s to other bases: 2, 10, any integer
  greater than 1, and any power of 2, along with the logarithms of 1 + x. These are
  `log_base_2_prec_round`, `log_base_10_prec_round`, `log_base_prec_round`,
  `log_base_power_of_2_prec_round`, `log_base_2_1_plus_x_prec_round`, and so on, and the other
  members of their families. Each part of the result is rounded only once. `ComplexFloat` also
  implements `LogBase2`, `LogBase10`, `LogBase`, `LogBasePowerOf2`, `LogBase2Of1PlusX`,
  `LogBase10Of1PlusX`, `LogBaseOf1PlusX`, `LogBasePowerOf2Of1PlusX`, and their in-place versions.
- Logarithms of `ComplexFloat`s, `ComplexBigExponentFloat`s, and `GaussianRational`s whose base is a
  `Float` or `BigExponentFloat`, or a `Rational` greater than 1, along with the logarithms of 1 + x.
  These are `log_base_float_base_prec_round`, `log_base_rational_base_prec_round`,
  `log_base_float_base_1_plus_x_prec_round`, `log_base_rational_base_1_plus_x_prec_round`,
  `log_base_gaussian_rational_float_base_prec_round`,
  `log_base_gaussian_rational_rational_base_prec_round`,
  `log_base_float_base_1_plus_x_gaussian_rational_prec_round`, and
  `log_base_rational_base_1_plus_x_gaussian_rational_prec_round`, and the other members of their
  families; for `ComplexBigExponentFloat`, `big_exponent_float_base` takes the place of
  `float_base`. Each part of the result is rounded only once. `ComplexFloat` also implements
  `LogBase`, `LogBaseOf1PlusX`, and their in-place versions for `&Float` and `&Rational` bases.
- Functions of `ComplexFloat` and `ComplexBigExponentFloat` that take a `GaussianRational` without
  rounding it first, in cases where the result generally can't be represented exactly:
  `sqrt_gaussian_rational_prec_round`, `exp_gaussian_rational_prec_round`,
  `exp_x_minus_1_gaussian_rational_prec_round`, `ln_gaussian_rational_prec_round`,
  `ln_1_plus_x_gaussian_rational_prec_round`, `log_base_2_gaussian_rational_prec_round`,
  `log_base_10_gaussian_rational_prec_round`, `log_base_gaussian_rational_prec_round`,
  `log_base_power_of_2_gaussian_rational_prec_round`, the corresponding functions for 1 + x,
  `abs_gaussian_rational_prec_round`, `arg_gaussian_rational_prec_round`,
  `polar_form_gaussian_rational_prec_round`, and their variants. Similarly,
  `from_polar_form_rational_prec_round` and its variants take `Rational`s. The functions involving
  angles also have versions for an arbitrary period and for multiples of π.
- `ProjectToRiemannSphere` and `ProjectToRiemannSphereAssign` for `ComplexFloat` and
  `ComplexBigExponentFloat`.
- Functions that round the parts of a complex float to other precisions: `ComplexFloat::set_prec_round`,
  `set_prec`, and the `from_complex_float_prec_round` and `from_complex_float_prec` families, and the
  `ComplexBigExponentFloat::round_to_prec_round` and `round_to_prec` families.
- Comparing the absolute values of a `Float` and a `GaussianInteger` or `GaussianRational` no longer
  squares the `Float` exactly when its exponent alone decides, which could take a large amount of
  time and memory.
- The digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$, correctly rounded, for `Float` and
  `BigExponentFloat`: `digamma_prec_round` and the other members of its family, including versions
  that take a `Rational`. `Float` also implements `Digamma` and `DigammaAssign`, and
  `primitive_float_digamma` and `primitive_float_digamma_rational` return primitive floats.
- The zeros of the digamma function, correctly rounded: `digamma_zero_prec_round` and
  `digamma_zero_prec` for `Float` and `BigExponentFloat`, and `primitive_float_digamma_zero`. The
  index of the zero is a `Natural`.
- The values of the gamma function at these zeros, which are its local extrema, correctly rounded:
  `gamma_extremum_prec_round`, `gamma_extremum_prec`, and `primitive_float_gamma_extremum`, with the
  same forms.
- The beta function $\mathrm{B}(x,y) = \Gamma(x)\Gamma(y)/\Gamma(x+y)$, correctly rounded, for `Float` and
  `BigExponentFloat`: `beta_prec_round` and the other members of its family, including versions that
  take one or two `Rational`s. `Float` also implements the new traits `Beta` and `BetaAssign`, and
  `primitive_float_beta` and `primitive_float_beta_rational` return primitive floats.
- The logarithm of the beta function, correctly rounded, for `Float` and `BigExponentFloat`, with the
  same forms as the beta function. `ln_beta_prec_round` and the other members of its family return
  `NaN` if the beta function is negative; `ln_abs_beta_prec_round` and the other members of its family
  give the logarithm of its absolute value, and its sign. `Float` also implements the new traits
  `LnBeta`, `LnBetaAssign`, `LnAbsBeta`, and `LnAbsBetaAssign`, and `primitive_float_ln_beta`,
  `primitive_float_ln_abs_beta`, and their `_rational` versions return primitive floats.
- Pochhammer's symbol, or the rising factorial, $(x)_n = x(x+1)\cdots(x+n-1)$, correctly rounded, for
  `Float` and `BigExponentFloat`: `pochhammer_prec_round` and the other members of its family,
  including versions that take a `Rational`. $n$ is a `Natural`, and may be very large. `Float` also
  implements the new traits `Pochhammer` and `PochhammerAssign`, and `primitive_float_pochhammer` and
  `primitive_float_pochhammer_rational` return primitive floats.
- The falling factorial $x^{\underline{n}} = x(x-1)\cdots(x-n+1)$, correctly rounded, for `Float` and
  `BigExponentFloat`, with the same forms as Pochhammer's symbol: `falling_factorial_prec_round` and
  the other members of its family. The trait `FallingFactorial` now has a type parameter for $n$,
  which is `u64` by default, and `Float` implements it, and the new trait `FallingFactorialAssign`,
  for `Natural`s. `primitive_float_falling_factorial` and
  `primitive_float_falling_factorial_rational` return primitive floats.
- The generalized Pochhammer symbol $(x)_y = \Gamma(x+y)/\Gamma(x)$, correctly rounded, for `Float` and
  `BigExponentFloat`: `generalized_pochhammer_prec_round` and the other members of its family,
  including versions that take two `Rational`s. $y$ needn't be an integer. `Float` also implements the
  new traits `GeneralizedPochhammer` and `GeneralizedPochhammerAssign`, and
  `primitive_float_generalized_pochhammer` and `primitive_float_generalized_pochhammer_rational`
  return primitive floats.
- The Barnes G-function $G(x)$, with $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, correctly rounded, for
  `Float` and `BigExponentFloat`: `barnes_g_prec_round` and the other members of its family,
  including versions that take a `Rational`. `Float` also implements the new traits `BarnesG` and
  `BarnesGAssign`, and `primitive_float_barnes_g` and `primitive_float_barnes_g_rational` return
  primitive floats.
- The Glaisher–Kinkelin constant $A \approx 1.282$ and the omega constant $\Omega \approx 0.567$,
  correctly rounded to any precision, for `Float` and `BigExponentFloat`:
  `glaisher_kinkelin_constant_prec_round`, `glaisher_kinkelin_constant_prec`,
  `omega_constant_prec_round`, and `omega_constant_prec`. The new traits `GlaisherKinkelinConstant`
  and `OmegaConstant` in `malachite_base::num::basic::traits` provide them for `f32` and `f64`, and
  are supertraits of `PrimitiveFloat`.
- The gamma function and its reciprocal use $\sqrt\pi$, $\Gamma(1/4)$, and $\Gamma(1/3)$ when the
  argument is a multiple of $1/4$, or a `Rational` whose denominator is 3 or 6, and isn't too large.
  The results are the same.
- The constants $\Gamma(1/4)$ and $\Gamma(1/3)$, correctly rounded to any precision, for `Float` and
  `BigExponentFloat`: `gamma_one_quarter_prec_round`, `gamma_one_quarter_prec`,
  `gamma_one_third_prec_round`, and `gamma_one_third_prec`. The new traits `GammaOneQuarter` and
  `GammaOneThird` in `malachite_base::num::basic::traits` provide them for `f32` and `f64`, and are
  supertraits of `PrimitiveFloat`, like those of the other constants.
- The polygamma functions $\psi^{(n)}(x)$, the derivatives of the digamma function, correctly rounded, for
  `Float` and `BigExponentFloat`: `polygamma_prec_round` and the other members of its family, including
  versions that take a `Rational`. $n$ is a `Natural`, and may be very large. `trigamma_prec_round` and
  its family are for $n = 1$. `Float` also implements the new traits `Polygamma`, `PolygammaAssign`,
  `Trigamma`, and `TrigammaAssign`, and `primitive_float_polygamma`, `primitive_float_trigamma`, and
  their `_rational` versions return primitive floats.
- `BigExponentFloat::factorial_prec_round` and `factorial_prec`, for correctly rounded factorials. They
  and the `Float` versions compute the gamma function if $n$ is large, so the time that they take
  hardly depends on how large $n$ is.
- `div_prec_round` and the other division functions of `Float` and `BigExponentFloat`, with the rounding
  mode `Nearest`, now round correctly if the quotient is exactly halfway between two numbers, the
  significand of the divisor fits in one limb, that of the dividend has at least two limbs more than
  the result, and the precision is a multiple of the limb width. The result was always rounded away
  from zero.
- `BigExponentFloat::exp_x_minus_1_prec_round`, `power_of_2_x_minus_1_prec_round`, and
  `power_of_10_x_minus_1_prec_round`, with their other forms, no longer panic or run out of memory
  if $x$ is negative and its exponent is about $2^{64}$ or greater.

## 0.15.0 — 2026-11-22

### Breaking and behavioral changes

- The crates now require Rust 1.100 or later (the workspace's `rust-version` was 1.90), so that they
  can use the never type `!`, which Rust 1.100 stabilized.
- `malachite_base::nevers::Never` and `NeverError` are gone; the never type `!` takes their place.
  `nevers()` now generates the (no) values of `!`, and `ToLatex` and `ToTypst` are implemented for
  `!`, so `None::<!>` still writes as $\bot$. `!` has no `FromStr` implementation, and none can be
  added outside the standard library, so `Never::from_str` has no replacement.
- malachite-base no longer depends on `getrandom`, which it had needed only for `rand` 0.8 on
  WebAssembly; its `random` feature builds there without it. The optional dependency's implicit
  `getrandom` feature is gone with it; enable `random` instead.
- malachite-nz no longer depends on `indoc`, which nothing used; the optional dependency's implicit
  `indoc` feature is gone with it.
- malachite-base no longer depends on `time`, which nothing used (the benchmark code times with
  `std::time`); the optional dependency's implicit `time` feature is gone with it.
- malachite-nz now requires `wide` 1.8.0 or later, which renamed the SIMD constructor `new` to
  `from_array`. `wide` 1.8.0 no longer depends on `safe_arch`, so that crate leaves the build.
- The `arithmetic` modules are being split up, since they had become catch-alls. The traits of
  `malachite_base::num::arithmetic::traits` now live in six modules: `num::arithmetic::traits` keeps
  the ring operations, rounding, shifts, roots, powers, and the `checked_`/`wrapping_`/
  `saturating_`/`overflowing_` variants; `num::modular::traits` has every `Mod*` and `ModPowerOf2*`
  trait along with reduction (`Mod`, `ModPowerOf2`, `NegMod`, `CeilingMod`, `RemPowerOf2`,
  `BalancedMod*`), divisibility (`DivisibleBy*`, `EqMod*`), and `Crt`; `num::number_theory::traits`
  has `Gcd`, `Lcm`, `ExtendedGcd`, `CoprimeWith`, the Kronecker, Jacobi, and Legendre symbols, and
  the combinatorial sequences (factorials, `BinomialCoefficient`, `Fibonacci`, `BellNumber`,
  `Primorial`, ...); `num::exponential::traits` has `Exp`, `Ln`, every `LogBase*` trait including
  the integer `FloorLogBase*`, `CeilingLogBase*`, and `CheckedLogBase*` ones, `PowerOf10`,
  `PowerOf2XMinus1`, and `Compound`; `num::elliptic::traits` has `Agm`, the first of the
  elliptic-integral functions; and `num::trigonometric::traits` and `num::hyperbolic::traits` have
  the trigonometric and hyperbolic functions and their inverses. Every moved trait is still
  re-exported from `num::arithmetic::traits` in this release, so existing imports keep compiling;
  the re-exports will be removed in the next release. The implementing modules moved the same way:
  in malachite-base, `num::modular`, `num::number_theory`, and `num::exponential` hold the
  primitive-integer implementations that were in `num::arithmetic`; in malachite-nz,
  `natural::modular`, `natural::number_theory`, and `natural::exponential` hold the corresponding
  `Natural` implementations, and `integer::modular` and `integer::number_theory` the `Integer` ones;
  in malachite-q, `rational::modular`, `rational::number_theory`, `rational::exponential`, and a new
  `rational::factorization` (for `express_as_power`) hold the `Rational` ones, and malachite-q's own
  traits (`Approximate`, `SimplestRationalInInterval`, `DenominatorsInClosedInterval`) moved from
  `rational::arithmetic::traits` to `rational::number_theory::traits`, with the same one-release
  re-export; in malachite-float, `float::arithmetic` keeps the ring operations, rounding, shifts,
  and roots, while `float::exponential`, `float::elliptic` (for `agm`), `float::trigonometric`,
  `float::hyperbolic`, and `float::number_theory` (for `factorial`) hold the rest. The implementing
  modules matter for docs.rs paths and for `crate_test_fn` users.
- The polynomial, vector, and matrix types and their traits are split the same way. In
  `malachite_base::polynomial`, the traits now live in `polynomial::arithmetic::traits` (the ring
  operations, division, composition, evaluation, and Taylor shifts), `polynomial::modular::traits`
  (operations with coefficients modulo $m$ or $2^k$, including modular division and composition),
  `polynomial::series::traits` (every `*Truncated` trait, including the modular ones and the
  compositional inverses), `polynomial::mod_polynomial::traits` (every `*ModPolynomial*` trait), and
  `polynomial::calculus::traits` (derivatives and integrals, including the modular ones); the
  `Polynomial` trait stays at `malachite_base::polynomial`, and `ModPolynomialData` and
  `ModComposeModPolynomialData` moved to `polynomial::modular` and `polynomial::mod_polynomial`. The
  linear-algebra traits (`Determinant`, `Rank`, `Nullspace`, `Solve`, `CharacteristicPolynomial`,
  `Permanent`, `Trace`, the LU decompositions, the echelon, Howell, Hermite, and Smith normal forms,
  `ElementaryDivisors`, and their `Mod*` and `ModPowerOf2*` versions) moved to the new
  `num::linear_algebra::traits`, and the modular vector and matrix traits (`ModDot`, `ModCross`,
  `ModEntrywiseMul`, `ModKroneckerProduct`, `ModElementSum`, ...) to `num::modular::traits`. The old
  paths keep resolving for this release. The implementing modules of `UnsignedPolynomial`,
  `NaturalPolynomial`, `IntegerPolynomial`, and `RationalPolynomial` split into `arithmetic`,
  `modular`, `series`, `mod_polynomial`, and `calculus`; those of the vector types into `arithmetic`
  and `modular`; and those of the matrix types into `arithmetic`, `modular`, and `linear_algebra`.
  When a name has both a coefficient modulus and an operation kind, the kind decides, so
  `mod_mul_truncated` is in `series` and `mod_determinant` in `linear_algebra`.

### malachite-base

- `exhaustive_chars` no longer stops short of the graphic `char`s that newer Unicode versions add.
  It had hardcoded the last graphic `char` of an older Unicode version, so with Rust 1.100's tables
  it skipped 11,328 `char`s and generated 1,100,736 instead of all 1,112,064; it now finds the end
  of the graphic `char`s from whatever Unicode version the standard library has. Which `char`s
  `char_is_graphic` counts as graphic, and so the output of the graphic-weighted random `char` and
  string generators, also follows the standard library's Unicode version, and changed with Rust
  1.100.
- The `LambertW0`, `LambertW0Assign`, `LambertWMinus1`, and `LambertWMinus1Assign` traits, in
  `num::exponential::traits`, for the two real branches of the Lambert $W$ function.
- The `TreeT0`, `TreeT0Assign`, `TreeTMinus1`, and `TreeTMinus1Assign` traits, in
  `num::exponential::traits`, for the two real branches of the tree function $T(x) = -W(-x)$.
- The `WrightOmega` and `WrightOmegaAssign` traits, in `num::exponential::traits`, for the Wright
  omega function.
- The `Gudermannian`, `GudermannianAssign`, `InverseGudermannian`, and
  `InverseGudermannianAssign` traits, in `num::hyperbolic::traits`, for the Gudermannian function
  and its inverse.
- The `Gamma`, `GammaAssign`, `ReciprocalGamma`, and `ReciprocalGammaAssign` traits, in the new
  `num::gamma::traits` module, for the gamma function and its reciprocal, and the `LnGamma`,
  `LnGammaAssign`, `LnAbsGamma`, and `LnAbsGammaAssign` traits, in the same module, for the
  logarithm of the gamma function and of its absolute value; the last two also return the sign of
  the gamma function.
- The `ShrRoundWithOrdering` and `ShrRoundWithOrderingAssign` traits, in
  `num::arithmetic::traits`, for right-shifting a number that is itself an approximation of an
  exact value, given its `Ordering` against that value, and rounding the result.
- The `Matrix` trait (`malachite_base::matrix`), for what every matrix type has in common, as
  `Vector` is for vectors: `from_elements`, `from_owned_elements` and their column-major forms,
  `from_row_slices` (from a `&[&[T]]` of rows),
  `zero`, `identity`, `rectangular_identity` (ones in positions $(i, i)$ of a matrix of any shape,
  as FLINT's `*_mat_one` gives), `standard_basis_matrix` (the matrix units $E_{ij}$), `to_elements`,
  `into_elements`, `elements_ref`, `height`, `width`, `is_square`, `is_empty`, `is_zero`,
  `is_zero_row` (whether a row is all zeros), `equal_rows` and `equal_columns` (whether two rows or
  two columns are equal), `is_identity`, `is_rectangular_identity`, `standard_basis_index` (the row
  and column of a standard basis matrix's 1, or `None`), `is_symmetric`, `is_skew_symmetric`,
  `is_diagonal`, `is_upper_triangular`, `is_lower_triangular` (the last three for any shape),
  `set_zero`, `transpose`, `transpose_assign`, `swap_rows` and `swap_columns` (FLINT's
  `fmpz_mat_swap_rows` and `fmpz_mat_swap_cols`, without the permutation array), `reverse_rows` and
  `reverse_columns` (FLINT's `fmpz_mat_invert_rows` and `fmpz_mat_invert_cols`), `window` and
  `into_window`, which copy the submatrix in given ranges of rows and columns into a new matrix
  (`into_window` reuses the matrix's storage, only truncating it for a prefix of the rows), and
  `set_window` and `set_window_owned`, which write a matrix into another with its top-left element
  at a given position, and `concat_vertical`, `concat_horizontal`, `into_concat_vertical`, and
  `into_concat_horizontal` (FLINT's `fmpz_mat_concat_vertical` and `fmpz_mat_concat_horizontal`; the
  `into_` forms take both matrices by value). It is implemented by `UnsignedMatrix<T>`,
  `NaturalMatrix`, `IntegerMatrix`, and `RationalMatrix`. Heights, widths, and indices are `u64`s
  throughout the matrix API, as they are for vectors; only `Index`/`IndexMut` take `usize`s.
- `Named` for every matrix type (`UnsignedMatrix<T>` for each primitive unsigned `T`, with the
  element type spelled out, as for `UnsignedVector<T>`).
- `ShortlexUnsignedMatrix<T>` and `ShortlexUnsignedMatrixRef` (and, in malachite-nz and malachite-q,
  `ShortlexNaturalMatrix`, `ShortlexIntegerMatrix`, `ShortlexRationalMatrix` and their `Ref`
  forms), wrappers giving matrices a total order for ordered collections: by number of elements,
  then height, then width, then lexicographically by the elements in row-major order. One-row
  matrices compare as their rows do under the vector shortlex order.
- `UnsignedMatrix<T>`, a matrix of primitive unsigned integers with the same layout and interface
  as malachite-nz's `IntegerMatrix`: the element and row/column constructors, `height`, `width`,
  `transpose`, `transpose_assign`, `Index`/`IndexMut` by `(row, column)`, `get`, `get_mut`,
  `Display`/`Debug`, `FromStr` (elements must fit in a `T`; no `'-'`), `ToLatex`, `ToTypst`, and
  serde support (elements serialize as JSON numbers).
- `unsigned_matrix::exhaustive` and `unsigned_matrix::random`, with the same generators as
  malachite-nz's `IntegerMatrix`, including the `_from_iterator` forms; as with `UnsignedVector`,
  the random elements are uniform (or striped) over the whole type, so there are no bit-count
  parameters.
- Square matrix generators: `exhaustive_unsigned_square_matrices`, its `_from_iterator` form,
  `random_unsigned_square_matrices`, its `_from_iterator` form, and
  `striped_random_unsigned_square_matrices` (malachite-nz and malachite-q gain the same for
  `IntegerMatrix`, `NaturalMatrix`, and `RationalMatrix`, with bit-count parameters); and
  `is_square` for every matrix type.
- `ModPowerOf2IsReduced`, `ModPowerOf2`, and `ModPowerOf2Assign` for `UnsignedMatrix<T>` (and, in
  malachite-nz, for `NaturalMatrix`), reducing every element modulo $2^k$ and keeping the shape.
- `ModPowerOf2Neg` and `ModPowerOf2NegAssign` for `UnsignedMatrix<T>` (and, in malachite-nz, for
  `NaturalMatrix`), negating every element modulo $2^k$; the elements must already be reduced.
- `ModNeg` and `ModNegAssign` for `UnsignedMatrix<T>` (and, in malachite-nz, for `NaturalMatrix`,
  with the modulus by value or by reference), negating every element modulo $m$; the elements must
  already be reduced.
- `ModPowerOf2Add`, `ModPowerOf2AddAssign`, `ModPowerOf2Sub`, and `ModPowerOf2SubAssign` for
  `UnsignedMatrix<T>` (and, in malachite-nz, for `NaturalMatrix`), adding or subtracting
  element by element modulo $2^k$; the elements must be reduced and the shapes must match.
- `ModPowerOf2Mul` and `ModPowerOf2MulAssign` by a scalar for `UnsignedMatrix<T>` (and, in
  malachite-nz, for `NaturalMatrix`, with the scalar by value or by reference), multiplying every
  element modulo $2^k$; the elements and the scalar must be reduced.
- `ModPowerOf2Mul` between `UnsignedMatrix<T>` and `UnsignedVector<T>` (and, in malachite-nz,
  between `NaturalMatrix` and `NaturalVector`), in both orders and with each operand by value or by
  reference: the matrix-vector product $Av$ and the vector-matrix product $vA$ modulo $2^k$. The
  elements must be reduced, and the vector's dimension must be the width (for $Av$) or the height
  (for $vA$) of the matrix.
- `ModMul` between `UnsignedMatrix<T>` and `UnsignedVector<T>` (and, in malachite-nz, between
  `NaturalMatrix` and `NaturalVector`, with the modulus by value or by reference), in both orders
  and with each operand by value or by reference: the matrix-vector product $Av$ and the
  vector-matrix product $vA$ modulo $m$. The elements must be reduced, and the vector's dimension
  must be the width (for $Av$) or the height (for $vA$) of the matrix.
- `<<` and `>>` (`Shl`, `ShlAssign`, `Shr`, and `ShrAssign`) by any primitive unsigned or signed
  type for `NaturalMatrix` and `IntegerMatrix`, with the matrix by value or by reference,
  multiplying every element by a power of 2 or dividing it and taking the floor, and keeping the
  shape; a negative amount shifts the other way. `EntrywiseShrRound` and `EntrywiseShrRoundAssign`
  (by unsigned or signed amounts) and `EntrywiseShlRound` and `EntrywiseShlRoundAssign` (by signed
  amounts) round every element with any rounding mode; `entrywise_shr_round(k, Down)` is FLINT's
  `fmpz_mat_scalar_tdiv_q_2exp`. `UnsignedMatrix<T>` gets `>>` and `EntrywiseShrRound` by any
  primitive unsigned type, as `UnsignedVector<T>` has.
- `ModPowerOf2Shl` and `ModPowerOf2ShlAssign` by any primitive unsigned type for
  `UnsignedMatrix<T>` (and, in malachite-nz, for `NaturalMatrix`), left-shifting every element
  modulo $2^k$ and keeping the shape; the elements must already be reduced.
- `ModShl` and `ModShlAssign` by any primitive unsigned type for `UnsignedMatrix<T>` (and, in
  malachite-nz, for `NaturalMatrix`, with the modulus by value or by reference), left-shifting every
  element modulo $m$ and keeping the shape; the elements must already be reduced.
- `ModAddMul`, `ModSubMul`, `ModPowerOf2AddMul`, and `ModPowerOf2SubMul` (and their `Assign` forms)
  for `UnsignedMatrix<T>` (and, in malachite-nz, for `NaturalMatrix`, in every combination of value
  and reference), computing $A \pm cB$ element by element modulo $m$ or $2^k$ for matrices of the
  same shape and a scalar $c$; the elements and the scalar must already be reduced. `mod_add_mul`
  on `UnsignedMatrix<T>` is FLINT's `nmod_mat_scalar_addmul_ui`.
- `RationalMatrix::to_numerators_and_denominator`, `into_numerators_and_denominator`, and
  `from_numerators_and_denominator` in malachite-q, converting between a `RationalMatrix` and an
  `IntegerMatrix` of numerators over a single `Natural` denominator (the least common multiple of
  the elements' denominators), as the `RationalVector` functions of the same names do.
- `ModMul` and `ModMulAssign` by a scalar for `UnsignedMatrix<T>` (and, in malachite-nz, for
  `NaturalMatrix`, with the scalar and the modulus each by value or by reference), multiplying every
  element modulo $m$ with the modulus's precomputed data computed once; the elements and the scalar
  must be reduced.
- `ModAdd`, `ModAddAssign`, `ModSub`, and `ModSubAssign` for `UnsignedMatrix<T>` (and, in
  malachite-nz, for `NaturalMatrix`, with the modulus by value or by reference), adding or
  subtracting element by element modulo $m$; the elements must be reduced and the shapes must
  match.
- `ModIsReduced`, `%` (`Rem` and `RemAssign`), `Mod`, and `ModAssign` for `UnsignedMatrix<T>` (and,
  in malachite-nz, for `NaturalMatrix`, with the modulus by value or by reference, plus
  `NaturalMatrix % T` giving an `UnsignedMatrix<T>`), reducing every element and keeping the shape.
- `row_iter`, `row_iter_mut`, `column_iter`, and `column_iter_mut` for `UnsignedMatrix<T>` (and, in
  malachite-nz and malachite-q, for `NaturalMatrix`, `IntegerMatrix`, and `RationalMatrix`),
  iterating over the elements of one row or column, immutably or mutably. The iterators are
  double-ended and know their length, and an out-of-range index panics.
- `rows`, `rows_mut`, `columns`, and `columns_mut` for every matrix type, double-ended iterators
  over all the rows or columns, each produced as an iterator over its elements, so a double loop
  over the elements needs no indices. They return new iterator types: `UnsignedMatrixRows`,
  `UnsignedMatrixRowsMut`, `UnsignedMatrixColumns`, `UnsignedMatrixColumnsMut`, and likewise for
  `NaturalMatrix`, `IntegerMatrix`, and `RationalMatrix`.
- `row` and `column` for every matrix type, copying one row or column into the matching vector
  type (`UnsignedVector<T>`, `NaturalVector`, `IntegerVector`, or `RationalVector`).
- `set_row`, `set_row_owned`, `set_column`, and `set_column_owned` for every matrix type, replacing
  one row or column with the elements of a vector of the matching type, taken by reference or by
  value. They panic if the index is out of range or the vector's dimension doesn't match.
- `exhaustive_unsigned_vectors_from_iterator` and
  `exhaustive_unsigned_vectors_with_dimension_from_iterator`, which take any cloneable element
  iterator (malachite-nz and malachite-q gain the same for `NaturalVector`, `IntegerVector`, and
  `RationalVector`); `exhaustive_unsigned_vectors` and `exhaustive_unsigned_vectors_with_dimension`
  now delegate to them. The exhaustive test generators for vectors reduced modulo $2^k$ or $m$ now
  enumerate the residue vectors for each modulus directly instead of filtering all vectors.
- `Cross` and `CrossAssign` traits in `malachite_base::num::arithmetic::traits`, for the cross
  product of two 3-dimensional vectors.
- `ModPowerOf2Cross` and `ModPowerOf2CrossAssign` traits, for the cross product of two
  3-dimensional vectors modulo $2^k$, and implementations for 3-dimensional `UnsignedVector<T>`s, in
  wrapping word arithmetic reduced at the end.
- `ModCross` and `ModCrossAssign` traits, for the cross product of two 3-dimensional vectors modulo
  $m$, and implementations for 3-dimensional `UnsignedVector<T>`s modulo a `T`.
- `AddDot`, `AddDotAssign`, `SubDot`, and `SubDotAssign` traits in
  `malachite_base::num::arithmetic::traits`, for adding the dot product of two vectors to a number
  or subtracting it, $x \pm \sum_i v_iw_i$; `DotReversed`, for the dot product of a vector and the
  reverse of another, $\sum_i v_iw_{n-1-i}$; and `AddDotReversed`, `AddDotReversedAssign`,
  `SubDotReversed`, and `SubDotReversedAssign`, for the reversed form with an initial term.
  Together they cover FLINT's `_fmpz_vec_dot_general`.
- `Mod` and `ModPowerOf2` versions of those nine traits: `ModAddDot`, `ModSubDot`,
  `ModDotReversed`, `ModAddDotReversed`, `ModSubDotReversed`, and their `Assign` forms, modulo
  $m$; and `ModPowerOf2AddDot` and the rest, modulo $2^k$. The number and the elements must
  already be reduced.
- These traits for `UnsignedVector<T>` with a `T` receiver and modulus. Modulo $m$ the products
  are summed exactly in one to three words and reduced once, the reversed sum by the same
  accumulator that the polynomial products use; `mod_dot_reversed` is FLINT's `_nmod_vec_dot_rev`.
  Modulo $2^k$ the products are summed in wrapping arithmetic and masked once.
- `random_ordered_unique_unsigned_vectors_with_dimension`,
  `striped_random_ordered_unique_unsigned_vectors_with_dimension`, and
  `random_ordered_unique_unsigned_vectors_with_dimension_from_iterator`, which generate
  `UnsignedVector`s whose elements are distinct and in ascending order, like FLINT's
  `_fmpq_vec_randtest_uniq_sorted`; and `exhaustive_ordered_unique_unsigned_vectors_with_dimension`,
  which generates every such vector once.
- `EntrywiseMul` and `EntrywiseMulAssign` traits, for the entrywise (Hadamard) product of two
  values such as vectors: $(v_0w_0, v_1w_1, \ldots, v_{n-1}w_{n-1})$.
- `ModEntrywiseMul`, `ModEntrywiseMulAssign`, `ModPowerOf2EntrywiseMul`, and
  `ModPowerOf2EntrywiseMulAssign` traits, for the entrywise product modulo $m$ or $2^k$, and their
  implementations for `UnsignedVector<T>` with a `T` modulus. Modulo $m$, the data for
  multiplying is precomputed once and shared by all the elements.
- A `ModEntrywiseInverse` trait, for inverting every entry of a value such as a vector modulo $m$,
  and its implementation for `UnsignedVector<T>`, like FLINT's `_nmod_vec_invert`: the product of
  the elements is inverted once and each inverse is recovered from partial products. It returns
  `None` if some element is not invertible, where FLINT assumes that every element is.
- A `ModPowerOf2EntrywiseInverse` trait, for inverting every entry modulo $2^k$, and its
  implementation for `UnsignedVector<T>`, by the same method as `mod_entrywise_inverse`. It
  returns `None` if $k > 0$ and some element is even.
- `ModDiv` for `UnsignedVector<T>`, dividing every element by a `T` modulo a `T`, like FLINT's
  `_fmpz_mod_vec_scalar_div_fmpz_mod`: an invertible divisor is inverted once. Unlike FLINT, a
  divisor that is not invertible is also handled, element by element, and the result is `None` if
  some element has no quotient.
- `PrimitiveUnsigned` now requires `ModDiv<Self, Self, Output = Self>`, as it already required
  `ModInverse`.
- A `ModPowerOf2Div` trait, for dividing modulo $2^k$, implemented for every unsigned primitive
  type. A quotient of $x$ by $y$ exists if and only if $x = 0$, or $y \neq 0$ and $x$ has at least
  as many trailing zeros as $y$; for an even $y$ the smallest quotient is returned.
  `PrimitiveUnsigned` now requires `ModPowerOf2Div<Self, Output = Self>`.
- `ModPowerOf2Div` for `UnsignedVector<T>`, dividing every element by a `T`. The inverse that all
  the quotients share is computed once.
- `TaylorShift` and `TaylorShiftAssign` traits in `malachite_base::polynomial`, for shifting a
  polynomial by a constant, $p(x + c)$.
- `Compose` and `ComposeAssign` traits in `malachite_base::polynomial`, for composing two
  polynomials, $p(q(x))$.
- `ModPowerOf2Compose` and `ModPowerOf2ComposeAssign` traits in `malachite_base::polynomial`, for
  composing two polynomials modulo $2^k$.
- `ModCompose` and `ModComposeAssign` traits in `malachite_base::polynomial`, for composing two
  polynomials modulo $m$.
- `ModCompose` and `ModComposeAssign` for `UnsignedPolynomial<T>` modulo a `T`, prime or not: a
  Taylor shift and a scaling for a linear inner polynomial, and otherwise Horner's rule or divide
  and conquer with the word-modulus multiplication kernels; nothing is divided modulo $m$.
- `ModPowerOf2Compose` and `ModPowerOf2ComposeAssign` for `UnsignedPolynomial<T>`, in wrapping word
  arithmetic reduced at the end: a Taylor shift and a scaling for a linear inner polynomial, and
  otherwise Horner's rule or divide and conquer.
- `ModPowerOf2TaylorShift` and `ModPowerOf2TaylorShiftAssign` traits in
  `malachite_base::polynomial`, for shifting a polynomial by a constant modulo $2^k$,
  $p(x + c) \bmod 2^k$.
- `ModTaylorShift` and `ModTaylorShiftAssign` traits in `malachite_base::polynomial`, for shifting
  a polynomial by a constant modulo $m$, $p(x + c) \bmod m$.
- `ModPowerOf2TaylorShift` and `ModPowerOf2TaylorShiftAssign` for `UnsignedPolynomial<T>` by a
  `T`, in wrapping word arithmetic reduced at the end: Horner's rule for short polynomials, and
  divide and conquer for long ones, computing the binomial coefficients modulo $2^k$ from their odd
  parts and powers of 2, without big integers.
- `ModTaylorShift` and `ModTaylorShiftAssign` for `UnsignedPolynomial<T>` by a `T`, modulo any
  `T`, prime or not: Horner's rule for short polynomials, and divide and conquer for long ones,
  computing $(x + c)^k$ modulo $m$ by repeated squaring, so nothing is divided modulo $m$.
- `Content`, `PrimitivePart`, `PrimitivePartAssign`, `ContentAndPrimitivePart`,
  `CanonicalPrimitivePart`, `CanonicalPrimitivePartAssign`, `ContentAndCanonicalPrimitivePart`, and
  `ContentChained` for `UnsignedMatrix<T>` (and, in malachite-nz, for `NaturalMatrix` and
  `IntegerMatrix`, and in malachite-q, for `RationalMatrix`, whose content is a `Rational` and whose
  primitive parts are `IntegerMatrix`s, without the `Assign` forms). They agree with the vector
  versions applied to the elements in row-major order: the canonical primitive part makes the first
  nonzero element in that order positive. `IntegerMatrix`'s content is FLINT's `fmpz_mat_content`.
- Generators of `UnsignedMatrix<T>`s with a given structure, in `unsigned_matrix::random` (and, in
  malachite-nz, the same for `NaturalMatrix`, with a `Natural` modulus):
  `random_unsigned_matrices_with_permuted_diagonal`, which places a given diagonal at random
  positions and yields the parity of the permutation; `random_unsigned_matrices_with_rank_mod`;
  `random_unsigned_lower_triangular_matrices_mod` and
  `random_unsigned_upper_triangular_matrices_mod`, with a unit or random nonzero diagonal; and
  `random_unsigned_matrices_from_elementary_operations_mod`, which applies random row and column
  additions and subtractions modulo $m$ to the matrices of another iterator. They are the
  counterparts of FLINT's `nmod_mat_randpermdiag`, `randrank`, `randtril`, `randtriu`, and
  `randops`.
- The `FactoradicDigits` trait, for the factorial number system: `to_factoradic_digits_asc` and
  `to_factoradic_digits_desc` express a number as digits $d_i$ with $x = \sum_i d_i i!$ and
  $0 \leq d_i \leq i$ (the always-zero $0!$ place omitted), and `from_factoradic_digits_asc` and
  `from_factoradic_digits_desc` read such digits back, returning `None` for a digit too large for
  its place or a value too large for the type. Digits are `u64`. Implemented for the unsigned
  primitive types.
- In malachite-base's `test_util`, `run_benchmark` now interleaves the timed calls of its series,
  rotating which series goes first in each round, after an untimed call; the first series of a
  benchmark had been timed about 10% slower than an identical later one.

### malachite-nz
- Generators of `IntegerMatrix`s with a given structure, in `integer_matrix::random`:
  `random_integer_matrices_with_permuted_diagonal` (FLINT's `fmpz_mat_randpermdiag`),
  `random_integer_matrices_with_rank`, whose nonzero elements have exactly the given number of bits
  (`fmpz_mat_randrank`), `random_integer_matrices_with_determinant`, for determinants whose absolute
  value fits in a `u64` (`fmpz_mat_randdet`), and
  `random_integer_matrices_from_elementary_operations`, which applies random row and column
  additions and subtractions to the matrices of another iterator (`fmpz_mat_randops`), preserving
  their rank and determinant.
- `Neg` (by value and by reference) and `NegAssign` for `IntegerMatrix` (and, in malachite-q, for
  `RationalMatrix`), negating every element, like FLINT's `fmpz_mat_neg` and `fmpq_mat_neg`.
- `Add` (every by-value/by-reference combination) and `AddAssign` for `NaturalMatrix` and
  `IntegerMatrix` (and, in malachite-q, `RationalMatrix`), adding element by element; matrices of
  different shapes panic.
- `Sub` (every by-value/by-reference combination) and `SubAssign` for `IntegerMatrix` (and, in
  malachite-q, `RationalMatrix`), subtracting element by element; matrices of different shapes
  panic.
- Scalar multiplication on both sides for `NaturalMatrix` and `IntegerMatrix` (and, in malachite-q,
  `RationalMatrix`): `Mul` of a matrix by an element and of an element by a matrix, in every
  by-value/by-reference combination, and `MulAssign` by an element.
- Matrix-vector and vector-matrix products for `NaturalMatrix` and `IntegerMatrix` (and, in
  malachite-q, `RationalMatrix`): `A * v`, the vector of dot products of the rows of `A` with `v`,
  and `v * A`, in every by-value/by-reference combination. A vector whose dimension doesn't match
  panics. Matrix-vector products use the same dot-product kernel as vectors; vector-matrix products
  accumulate the rows in storage order; the rational versions clear denominators so the product is
  computed over the integers and each result element is reduced once.
- `IntegerMatrix`, a matrix of `Integer`s stored as a public `Vec` of elements in row-major order
  with private height and width (FLINT's `fmpz_mat_t` layout, without the window stride). It has
  constructors from elements in row-major order (`from_elements`, `from_owned_elements`) or
  column-major order (`from_elements_column_major`, `from_owned_elements_column_major`), and from
  `IntegerVector` rows or columns (`from_rows`, `from_owned_rows`, `from_columns`,
  `from_owned_columns`). It also has `height`, `width`, `transpose`, and `transpose_assign`, and
  serde support (dimensions and elements, validated on deserialization).
- `integer_matrix::exhaustive` and `integer_matrix::random` (likewise `natural_matrix::*`):
  `exhaustive_integer_matrices` and `exhaustive_integer_matrices_with_dimensions`, each with a
  `_from_iterator` form taking any cloneable element iterator (so, for example, matrices over $Z/m$
  can be enumerated directly), and `random_integer_matrices`,
  `random_integer_matrices_with_dimensions`, and their striped and `_from_iterator` forms. Random
  shapes have independent geometric heights and widths.
- `Index<(usize, usize)>` and `IndexMut<(usize, usize)>` for `IntegerMatrix`, so `m[(i, j)]` is the
  element in row `i` and column `j`, and `get(i, j)` and `get_mut(i, j)` (taking `u64`s), which
  return `None` instead of panicking. Each index is checked against its own dimension.
- `Display` and `Debug` for `IntegerMatrix` (identical): `[1, 2; 3, 4]`, with rows separated by
  `; `. A matrix with no rows or no columns is written with its dimensions, as in `[]_{4,0}`.
- `ToLatex` for `IntegerMatrix`, a `pmatrix` environment such as
  `\begin{pmatrix}1&2\\3&4\end{pmatrix}` (`\begin{pmatrix}\end{pmatrix}_{4\times 0}` when empty),
  and `ToTypst`, a `mat` call such as `mat(1, 2; 3, 4)` (`mat()_(4 times 0)` when empty).
- `FromStr` for `IntegerMatrix`, reading back the `Display` format. `[]_{h,w}` requires at least
  one of `h` and `w` to be zero, and a bare `[]` is rejected.
- `NaturalMatrix`, a matrix of `Natural`s with the same layout and interface as `IntegerMatrix`:
  the element and row/column constructors, `height`, `width`, `transpose`, `transpose_assign`,
  `Index`/`IndexMut` by `(row, column)`, `get`, `get_mut`, `Display`/`Debug`, `FromStr` (which
  rejects negative elements, including `-0`), `ToLatex`, `ToTypst`, and serde support.
- `From<UnsignedMatrix<T>>` and `From<&UnsignedMatrix<T>>` for `NaturalMatrix`, for every primitive
  unsigned `T`.
- `PartialEq<UnsignedMatrix<T>>` for `NaturalMatrix` and `PartialEq<NaturalMatrix>` for
  `UnsignedMatrix<T>`: equal when the shapes match and every element is equal.
- `PartialEq` in both directions between `IntegerMatrix` and `UnsignedMatrix<T>`, and between
  `IntegerMatrix` and `NaturalMatrix`.
- `TryFrom<NaturalMatrix>` and `TryFrom<&NaturalMatrix>` for `UnsignedMatrix<T>`, failing with
  `UnsignedMatrixFromNaturalMatrixError` when an element is too large for `T`, and the matching
  `ConvertibleFrom<&NaturalMatrix>`.
- `From<UnsignedMatrix<T>>` and `From<&UnsignedMatrix<T>>` for `IntegerMatrix`, for every primitive
  unsigned `T`, and `From<NaturalMatrix>` for `IntegerMatrix`. With `AddMulAssign`, the by-reference
  conversion covers FLINT's `fmpz_mat_scalar_addmul_nmod_mat_ui`.
- `TryFrom<IntegerMatrix>` and `TryFrom<&IntegerMatrix>` for `UnsignedMatrix<T>` (failing with
  `UnsignedMatrixFromIntegerMatrixError` when an element is negative or too large for `T`) and for
  `NaturalMatrix` (failing with `NaturalMatrixFromIntegerMatrixError` when an element is
  negative; the by-value form reuses each element's limbs), and the matching
  `ConvertibleFrom<&IntegerMatrix>` impls.
- `BalancedMod` (by a `Natural`) and `BalancedModPowerOf2` for `NaturalMatrix`, giving an
  `IntegerMatrix` of the representatives closest to zero, and, for `IntegerMatrix`, `Mod` (by a
  `Natural`, or by a primitive unsigned `T` giving an `UnsignedMatrix<T>`), `%` (`Rem` and
  `RemAssign` by an `Integer`), `ModPowerOf2`, `RemPowerOf2`, `RemPowerOf2Assign`, `BalancedMod`,
  `BalancedModAssign`, `BalancedModPowerOf2`, and `BalancedModPowerOf2Assign`, matching the vector
  forms. Every element is reduced and the shape is unchanged.
- `Cross` and `CrossAssign` for 3-dimensional `IntegerVector`s.
- `CheckedAbs` for `NaturalVector` and `IntegerVector`, returning the Euclidean norm as a `Natural`
  when the sum of the squares of the elements is a perfect square, and `None` otherwise.
- `ModPowerOf2Cross` and `ModPowerOf2CrossAssign` for 3-dimensional `NaturalVector`s, using limbs
  when $2^k$ fits in one.
- `ModCross` and `ModCrossAssign` for 3-dimensional `NaturalVector`s modulo a `Natural`, using limbs
  when $m$ fits in one.
- `AddDot`, `SubDot`, `AddDotReversed`, `SubDotReversed`, and their `Assign` forms for `Integer`
  with `IntegerVector`s and `Natural` with `NaturalVector`s, and `DotReversed` for `IntegerVector`
  and `NaturalVector`, like FLINT's `_fmpz_vec_dot_general`: the initial term and the products are
  accumulated together, in a three-limb accumulator for small products and limb buffers for the
  rest. The receiver may be taken by value or by reference, and the vectors in every combination.
  For a `Natural`, subtracting a dot product greater than the receiver panics, as `sub_mul` does.
- The `Mod` and `ModPowerOf2` dot traits above for `Natural` with `NaturalVector`s, with the
  receiver, the vectors, and a `Natural` modulus by value or by reference. A modulus that fits in a
  limb uses the `UnsignedVector<Limb>` implementation; a larger one reduces the exact dot product
  once. `mod_dot_reversed` is FLINT's `_fmpz_mod_vec_dot_rev`.
- The same ordered, distinct-element generators, random, striped, and exhaustive, for
  `NaturalVector` and `IntegerVector`: `random_ordered_unique_natural_vectors_with_dimension`,
  `exhaustive_ordered_unique_integer_vectors_with_dimension`, and the rest.
- `EntrywiseMul` and `EntrywiseMulAssign` for `NaturalVector` and `IntegerVector`, with both
  vectors by value or by reference.
- `ModEntrywiseMul`, `ModPowerOf2EntrywiseMul`, and their `Assign` forms for `NaturalVector`, with
  the vectors and a `Natural` modulus by value or by reference. `mod_entrywise_mul` is FLINT's
  `_fmpz_mod_vec_mul`.
- `ModEntrywiseInverse` for `NaturalVector`, with the vector and a `Natural` modulus by value or
  by reference, by the same method.
- `ModPowerOf2EntrywiseInverse` for `NaturalVector`, with the vector by value or by reference.
- `ModDiv` for `NaturalVector`, with the vector, the `Natural` divisor, and the modulus by value
  or by reference. `mod_div` is FLINT's `_fmpz_mod_vec_scalar_div_fmpz_mod`.
- `ModPowerOf2Div` for `Natural`, with both arguments by value or by reference, and for
  `NaturalVector`, with the vector and the `Natural` divisor by value or by reference.
- `Compose` and `ComposeAssign` for `IntegerPolynomial`, like FLINT's `fmpz_poly_compose`: a
  Taylor shift and a scaling for a linear inner polynomial, done in place when the outer polynomial
  is owned; otherwise Horner's rule for short outer polynomials and divide and conquer for longer
  ones, switching at a length that depends on the size of the coefficients.
- `ModCompose` and `ModComposeAssign` for `NaturalPolynomial` modulo a `Natural`, prime or not,
  keeping the coefficients reduced throughout, and using limbs when $m$ fits in a limb.
- `ModPowerOf2Compose` and `ModPowerOf2ComposeAssign` for `NaturalPolynomial`, keeping the
  coefficients reduced throughout, and using wrapping limb arithmetic when $2^k$ fits in a limb.
- `Compose` and `ComposeAssign` for `NaturalPolynomial`, using the same algorithms; composing
  polynomials with non-negative coefficients keeps every coefficient non-negative.
- `TaylorShift` and `TaylorShiftAssign` for `IntegerPolynomial` by an `Integer`, like FLINT's
  `fmpz_poly_taylor_shift`: Horner's rule, with word, double-word, and limb-array fast paths for a
  shift by 1, for short polynomials, and divide and conquer for long ones, with cutoffs measured
  for Malachite's multiplication.
- `TaylorShift` and `TaylorShiftAssign` for `NaturalPolynomial` by a `Natural`, using the same
  algorithms; a shift by a non-negative number keeps every coefficient non-negative.
- `ModPowerOf2TaylorShift` and `ModPowerOf2TaylorShiftAssign` for `NaturalPolynomial`, keeping the
  coefficients reduced throughout: divide and conquer with modular multiplication for long
  polynomials, and Horner's rule for short ones, using the exact shift by 1 or wrapping word
  arithmetic when they apply.
- `ModTaylorShift` and `ModTaylorShiftAssign` for `NaturalPolynomial` by a `Natural`, modulo any
  `Natural`, prime or not: divide and conquer for long polynomials, with the binomial coefficients
  computed exactly and then reduced, so nothing is divided modulo $m$; Horner's rule for short
  ones, using the exact shift by 1, or precomputed word or `Natural` modular multiplication.
- `NaturalVector::multi_mod`, `IntegerVector::multi_mod`, `NaturalMatrix::multi_mod`, and
  `IntegerMatrix::multi_mod`, which reduce a vector or matrix modulo several word-sized moduli,
  returning one `UnsignedVector<Limb>` or `UnsignedMatrix<Limb>` of residues per modulus, like
  FLINT's `fmpz_mat_multi_mod_ui`. With more than 200 pairwise-coprime moduli, each element is
  reduced through a comb; otherwise modulo each modulus separately.
- `NaturalMatrix::multi_crt` and `IntegerMatrix::multi_balanced_crt`, which combine one matrix of
  residues per word-sized modulus into the matrix of canonical or balanced representatives, like
  FLINT's `fmpz_mat_multi_CRT_ui`, with the conventions of the vector functions.
- `Crt` for `NaturalMatrix` and `BalancedCrt` for `IntegerMatrix`, combining a matrix of residues
  modulo a `Natural` with an `UnsignedMatrix<Limb>` of residues modulo a `Limb`, in every
  combination of value and reference, like FLINT's `fmpz_mat_CRT_ui`. The inverse of the first
  modulus is computed once, and `None` is returned if the moduli are not coprime.
- `Trace`, a new trait with `to_trace` (by reference) and `into_trace` (by value), the sum of the
  diagonal elements of a square matrix, for `NaturalMatrix`, `IntegerMatrix`, and `RationalMatrix`,
  like FLINT's `fmpz_mat_trace` and `fmpq_mat_trace`. It panics if the matrix is not square.
- `ModPowerOf2Trace`, a new trait with `to_mod_power_of_2_trace` and `into_mod_power_of_2_trace`,
  the trace modulo $2^k$, for `UnsignedMatrix<T>` and `NaturalMatrix`. Every element must be reduced
  modulo $2^k$, and the matrix must be square.
- `ModTrace`, a new trait with `to_mod_trace` and `into_mod_trace`, the trace modulo $m$, for
  `UnsignedMatrix<T>` and for `NaturalMatrix` with the modulus by value or by reference, like
  FLINT's `nmod_mat_trace` and `fmpz_mod_mat_trace`. Every element must be reduced modulo $m$, and
  the matrix must be square.
- `Mul` and `MulAssign` for `IntegerMatrix` and `NaturalMatrix`, the matrix product, with each
  operand by value or by reference, like FLINT's `fmpz_mat_mul`, choosing among FLINT's kernels for
  elements that fit in one or two words, Waksman's and Strassen's algorithms, a multimodular
  algorithm, and the classical algorithm, which handles inner dimensions of 1 and 2 directly and
  otherwise takes a dot product of each row with each column, read in place at a stride. `MulAssign`
  writes the product back into the first matrix's storage; with the classical algorithm, multiplying
  by a square matrix needs only one row of additional memory. Both panic unless the width of the
  first matrix is the height of the second.
- `Square` and `SquareAssign`, and `Pow<u64>` and `PowAssign<u64>`, for `IntegerMatrix` and
  `NaturalMatrix`, with the matrix by value or by reference, like FLINT's `fmpz_mat_sqr` and
  `fmpz_mat_pow`. Squaring chooses as FLINT does between Bodrato's algorithm and multiplying the
  matrix by itself; powers use left-to-right binary powering and stop early at a zero power. Both
  panic unless the matrix is square.
- `ModMul` and `ModMulAssign` between two `UnsignedMatrix<T>`s, with each operand by value or by
  reference: the matrix product modulo $m$, like FLINT's `nmod_mat_mul`, choosing between the
  classical algorithm (which packs several elements into a word when the modulus is small enough)
  and Strassen–Winograd multiplication as FLINT does with one thread. The elements must be reduced,
  and the width of the first matrix must be the height of the second.
- `ModMul` and `ModMulAssign` between two `NaturalMatrix`es and a `Natural` modulus, with each
  operand by value or by reference: the matrix product modulo $m$, like FLINT's `fmpz_mod_mat_mul`.
  When the modulus fits in a limb the product is the `UnsignedMatrix<Limb>` one; otherwise the exact
  product is computed and each element reduced. The elements must be reduced, and the width of the
  first matrix must be the height of the second.
- `ModSquare` and `ModSquareAssign` for square `UnsignedMatrix<T>`s, and for square
  `NaturalMatrix`es with a `Natural` modulus in malachite-nz, with the matrix (and modulus) by value
  or by reference: the square modulo $m$. `UnsignedMatrix`es are multiplied by themselves as by
  `ModMul` (FLINT has no `nmod_mat_sqr`); `NaturalMatrix`es use the `UnsignedMatrix<Limb>` square
  when the modulus fits in a limb and otherwise reduce the exact square, like FLINT's
  `fmpz_mod_mat_sqr`. The elements must be reduced, and the matrix must be square.
- `ModPow<u64>` and `ModPowAssign<u64>` for square `UnsignedMatrix<T>`s, and for square
  `NaturalMatrix`es with a `Natural` modulus in malachite-nz, with the matrix (and modulus) by value
  or by reference: the power modulo $m$, like FLINT's `nmod_mat_pow` and `fmpz_mod_mat_pow_ui`, by
  left-to-right binary powering that stops early at a zero power; $A^0$ is the identity reduced
  modulo $m$. `NaturalMatrix`es use the `UnsignedMatrix<Limb>` power when the modulus fits in a
  limb. The elements must be reduced, and the matrix must be square.
- `Mul` and `MulAssign` between two `RationalMatrix`es in malachite-q, with each operand by value
  or by reference: the matrix product, like FLINT's `fmpq_mat_mul`. Each row of the first matrix
  and each column of the second is cleared of denominators (in place for an operand taken by
  value), the integer matrices are multiplied, and each element is divided by its row's and
  column's denominators and reduced once; when the inner dimension is 1, the product is computed
  in rational arithmetic instead, as by FLINT's `fmpq_mat_mul_direct`. The width of the first
  matrix must be the height of the second.
- `Mul` between a `RationalMatrix` and an `IntegerMatrix`, in either order, and `MulAssign` of a
  `RationalMatrix` by an `IntegerMatrix`, with each operand by value or by reference, like FLINT's
  `fmpq_mat_mul_fmpz_mat` and `fmpq_mat_mul_r_fmpz_mat`: only the rational factor's denominators
  are cleared.
- `Square` and `SquareAssign` for square `RationalMatrix`es in malachite-q, with the matrix by value
  or by reference. FLINT has no `fmpq_mat_sqr`: the square is the product of the matrix with
  itself, except that when every row and column has the same denominator $d$, the integer matrix
  $N = dA$ is squared (with Bodrato's algorithm for small matrices) and divided by $d^2$.
- `Pow<u64>` and `PowAssign<u64>` for square `RationalMatrix`es in malachite-q, with the matrix by
  value or by reference. FLINT has no `fmpq_mat_pow`: when the common denominator $d$ of all the
  elements is not much larger than the rows' own denominators, the integer matrix $N = dA$ is
  raised to the power and $N^k/d^k$ is reduced once; otherwise the matrix is raised to the power by
  binary powering in rational arithmetic.
  `Pow<i64>` and `PowAssign<i64>` also accept negative exponents: the matrix is inverted first and
  the inverse raised to the power, panicking if the matrix is singular, as `Rational::pow` does
  for 0. With both impls, an exponent literal needs a suffix, such as `a.pow(3u64)`.
- New `KroneckerProduct` and `KroneckerProductAssign` traits in malachite-base, implemented for
  `NaturalMatrix` and `IntegerMatrix` in malachite-nz and `RationalMatrix` in malachite-q, with
  each operand by value or by reference: the Kronecker product $A \otimes B$, the block matrix whose
  block $(i, j)$ is $A_{ij}B$, like FLINT's `fmpz_mat_kronecker_product` and
  `fmpq_mat_kronecker_product`. The product is written one row at a time, in storage order.
- New `ModKroneckerProduct` and `ModKroneckerProductAssign` traits in malachite-base, implemented
  for `UnsignedMatrix<T>` with a `T` modulus and, in malachite-nz, `NaturalMatrix` with a `Natural`
  modulus, with each operand by value or by reference: the Kronecker product modulo $m$ of two
  matrices whose elements are reduced. `UnsignedMatrix` products share one precomputation of the
  modular-multiplication data; `NaturalMatrix`es use the `UnsignedMatrix<Limb>` product when $m$
  fits in a limb.
- New `ModPowerOf2KroneckerProduct` and `ModPowerOf2KroneckerProductAssign` traits in
  malachite-base, implemented for `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix`, with
  each operand by value or by reference: the Kronecker product modulo $2^k$ of two matrices whose
  elements are reduced. `UnsignedMatrix` elements are wrapping products with the high bits
  cleared; `NaturalMatrix`es use the `UnsignedMatrix<Limb>` product when $2^k$ fits in a limb.
- New `ModStrongEchelonForm`, `ModStrongEchelonFormAssign`, `ModHowellForm`, and
  `ModHowellFormAssign` traits in malachite-base, implemented for `UnsignedMatrix<T>` and, in
  malachite-nz, `NaturalMatrix`, with the matrix by value or by reference: the strong echelon form
  and the Howell form modulo $m$ of a matrix whose elements are reduced, like FLINT's
  `nmod_mat_strong_echelon_form`, `nmod_mat_howell_form`, `fmpz_mat_strong_echelon_form_mod`, and
  `fmpz_mat_howell_form_mod`. Both forms are canonical, so they work for composite $m$. A matrix
  with fewer rows than columns is first given zero rows until it is square. `NaturalMatrix`es use
  the `UnsignedMatrix<Limb>` kernel when $m$ fits in a limb.
- New `ModSolveLowerTriangular` and `ModSolveUpperTriangular` traits in malachite-base,
  implemented for `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix` (whose moduli are
  taken by value or by reference), with each matrix by value or by reference: the solution modulo
  $m$ of $LX = B$ or $UX = B$ for a square triangular matrix, reading only its triangle, with a
  `unit_diagonal` flag, like FLINT's `nmod_mat_solve_tril` and `nmod_mat_solve_triu`. Large systems
  are split in half recursively; small ones are solved by substitution, one row at a time.
- New `ModLuDecomposition`, `ModRank`, and `ModDeterminant` traits in malachite-base, implemented
  for `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix` (whose moduli are taken by value or
  by reference), with the matrix by value or by reference. `mod_lu_decomposition` returns
  a permutation $P$, a unit lower triangular $L$, and a row echelon $U$ with $PA = LU$ modulo a
  prime, choosing pivots as FLINT's `nmod_mat_lu` does; `mod_rank` is the rank modulo a prime,
  like `nmod_mat_rank`; and `mod_determinant` is the determinant modulo any modulus, like
  `nmod_mat_det`, with closed formulas, Berkowitz's algorithm, LU decomposition, or Euclidean row
  operations depending on the size and the modulus. A composite modulus makes the LU decomposition
  and the rank panic only at a non-invertible pivot.
- New `FractionFreeLuDecomposition` trait in malachite-base, implemented in malachite-nz for
  `IntegerMatrix`, by value or by reference: a permutation $P$, a lower triangular $L$, a row
  echelon $U$, and the last pivot $d$, with $PA = LD^{-1}U$ for the diagonal matrix $D$ of products
  of consecutive pivots, computed by Bareiss's fraction-free elimination with FLINT's pivots, like
  `fmpz_mat_fflu`.
- New `ModSolve` trait in malachite-base, implemented for `UnsignedMatrix<T>` with matrix and
  `UnsignedVector<T>` right-hand sides and, in malachite-nz, `NaturalMatrix` with matrix and
  `NaturalVector` right-hand sides (and moduli by value or by reference), each operand by value or
  by reference: a solution of $AX =
  B$ or $Ax = b$ modulo a prime for any shape and rank, or `None`, matching FLINT's
  `nmod_mat_can_solve` and `fmpz_mod_mat_can_solve`; and `ModInverse` for `UnsignedMatrix<T>` and
  `NaturalMatrix`, the inverse modulo a prime, or
  `None` for a singular matrix, like `nmod_mat_inv`.
- New `ModReducedRowEchelonForm`, `ModReducedRowEchelonFormAssign`, `ModNullspace`, and
  `ModLeftNullspace` traits in malachite-base, implemented for `UnsignedMatrix<T>` and, in
  malachite-nz, `NaturalMatrix` (with the modulus by value or by reference), with the matrix by
  value or by reference: the reduced row echelon form modulo a prime, like FLINT's `nmod_mat_rref`
  and `fmpz_mod_mat_rref`, and bases of the right and left nullspaces, like `nmod_mat_nullspace`,
  `fmpz_mod_mat_nullspace`, and `nmod_mat_left_nullspace`, with exactly as many basis vectors as the
  nullity.
- `RationalMatrix::to_numerators_and_row_denominators`, `into_numerators_and_row_denominators`,
  `to_numerators_and_column_denominators`, and `into_numerators_and_column_denominators`, which
  clear the denominators of each row, or each column, returning an `IntegerMatrix` and a
  `NaturalVector` of denominators, like FLINT's `fmpq_mat_get_fmpz_mat_rowwise` and
  `fmpq_mat_get_fmpz_mat_colwise`.
- `ModPowerOf2Mul` and `ModPowerOf2MulAssign` between two `UnsignedMatrix<T>`s, and between two
  `NaturalMatrix`es in malachite-nz, with each operand by value or by reference: the matrix product
  modulo $2^k$. `UnsignedMatrix`es are multiplied in wrapping arithmetic, with Strassen's algorithm
  above a dimension that depends on the width of `T` (48 for 64-bit elements), and all but the
  lowest $k$ bits are cleared at the end; `NaturalMatrix`es use the same product when $2^k$ fits in
  a limb and otherwise reduce the exact product. The elements must be reduced, and the width of the
  first matrix must be the height of the second.
- `ModPowerOf2Square` and `ModPowerOf2SquareAssign` for square `UnsignedMatrix<T>`s, and for square
  `NaturalMatrix`es in malachite-nz, with the matrix by value or by reference: the square modulo
  $2^k$, computed as the product of the matrix with itself (with Strassen's algorithm for large
  `UnsignedMatrix`es); `NaturalMatrix`es whose modulus does not fit in a limb reduce the exact
  square. The elements must be reduced, and the matrix must be square.
- `ModPowerOf2Pow<u64>` and `ModPowerOf2PowAssign<u64>` for square `UnsignedMatrix<T>`s, and for
  square `NaturalMatrix`es in malachite-nz, with the matrix by value or by reference: the power
  modulo $2^k$, by left-to-right binary powering with every product reduced, stopping early if a
  power is the zero matrix. The 0th power is the identity matrix reduced modulo $2^k$. The elements
  must be reduced, and the matrix must be square.
- Performance: `XXXAddYYYToZZZ` and `XXXXAddYYYYToZZZZ` for `u8` through `u64` and `usize` now add
  the low two values as one double-width value, so that on aarch64 the carries chain through
  add-with-carry instructions instead of being recombined from two overflow flags. With the bounds
  checks removed from its inner loops, this makes the double-word kernel of `IntegerMatrix` and
  `NaturalMatrix` multiplication 1.4 to 1.7 times faster for dimensions 16 to 64; the small-element
  kernels that sum in three words are about 18% faster, and `ModDot` for `UnsignedVector<u64>` about
  14%.
- Performance: the dot products behind the classical multiplication of `IntegerMatrix`es and
  `NaturalMatrix`es, matrix-vector multiplication, and classical truncated and middle polynomial
  multiplication reuse their summing buffers across the dot products of one product, instead of
  allocating them for each, which makes classical matrix multiplication of large elements 1.3 to 2.2
  times faster. `MulAssign` for matrices whose elements fit in two words writes each element of the
  product into the old element's limbs where it can, which is up to 35% faster.
- `DivExact` (by value and by reference) and `DivExactAssign` of `UnsignedMatrix<T>` by a `T`,
  dividing every element by a scalar that divides it exactly.
- New `Solve` and `Inverse` traits in malachite-base, implemented in malachite-nz for
  `IntegerMatrix`, with the matrix by value or by reference. `solve` takes an `IntegerMatrix` or
  `IntegerVector` right-hand side, by value or by reference, and returns an integer solution $X$ and
  a nonzero denominator $d$ with $AX = dB$, or `None` if there is no solution, for a matrix of any
  shape and rank: square nonsingular systems are solved as FLINT's `fmpz_mat_solve` does (Cramer's
  rule, fraction-free LU decomposition, Dixon's $p$-adic lifting, or a multimodular algorithm,
  depending on the dimensions), and all others as `fmpz_mat_can_solve` does. `inverse` returns an
  integer matrix $B$ and a nonzero denominator $d$ with $AB = dI$, or `None` for a singular matrix,
  like `fmpz_mat_inv`.
- New `Determinant` trait in malachite-base, implemented in malachite-nz for `IntegerMatrix` and
  in malachite-q for `RationalMatrix`, with the matrix by value or by reference. The integer
  determinant is computed as FLINT's `fmpz_mat_det` computes it: by cofactor expansion, Bareiss's
  fraction-free elimination, or a multimodular algorithm, which above dimension 59 may first find a
  large divisor of the determinant by solving a linear system; the rational determinant clears the
  denominators of each row and divides the integer determinant by their product, like
  `fmpq_mat_det`.
- New `Rank`, `ReducedRowEchelonForm`, `ReducedRowEchelonFormAssign`, and `Nullspace` traits in
  malachite-base, implemented in malachite-nz for `IntegerMatrix` and in malachite-q for
  `RationalMatrix`, with the matrix by value or by reference. For `IntegerMatrix`, the reduced row
  echelon form is fraction-free: `reduced_row_echelon_form` returns it with its denominator and
  `reduced_row_echelon_form_assign` returns the denominator, as FLINT's `fmpz_mat_rref` computes
  them (by fraction-free LU decomposition or, depending on the shape, from the structure found
  modulo a prime and certified); `rank` is `fmpz_mat_rank`, and `nullspace` is
  `fmpz_mat_nullspace`, with exactly as many columns as the nullity. For `RationalMatrix`, the
  reduced row echelon form is `fmpq_mat_rref`'s, the rank is that of the matrix cleared of row
  denominators, and the nullspace basis is read off the reduced row echelon form, with 1 in each
  free variable's position.
- New `HermiteNormalForm`, `HermiteNormalFormAssign`, and `HermiteNormalFormAndTransform` traits
  in malachite-base, implemented in malachite-nz for `IntegerMatrix`, with the matrix by value or
  by reference, and `IntegerMatrix::is_in_hermite_normal_form`. The Hermite normal form is found as
  FLINT's `fmpz_mat_hnf` finds it, by the classical algorithm for matrices with few rows and the
  algorithm of Pernet and Stein (or, for full column rank, that of Kannan and Bachem) otherwise,
  with cutoffs measured for Malachite and with primes tried in increasing order rather than at
  random. `hermite_normal_form_and_transform` also returns a unimodular $U$ with $UA = H$, as
  `fmpz_mat_hnf_transform` does, with FLINT's choice of $U$ when it is not unique.
- New `SmithNormalForm`, `SmithNormalFormAssign`, `SmithNormalFormAndTransforms`, and
  `ElementaryDivisors` traits in malachite-base, implemented in malachite-nz for `IntegerMatrix`,
  with the matrix by value or by reference, and `IntegerMatrix::is_in_smith_normal_form`. The Smith
  normal form is found as FLINT's `fmpz_mat_snf` finds it, by alternating row and column Hermite
  normal forms, except that matrices whose smaller dimension is at most 4 are reduced by the
  algorithm of Kannan and Bachem. `smith_normal_form_and_transforms` also returns unimodular $U$
  and $V$ with $UAV = S$, FLINT's choices, as `fmpz_mat_snf_transform` does. `elementary_divisors`
  returns the nonzero diagonal elements of the Smith normal form, found by Lübeck's algorithm for
  matrices of rank at least 32 whose Hermite normal form has word-sized pivots, as by
  `fmpz_mat_elementary_divisors`.
- New `ModPowerOf2HowellForm`, `ModPowerOf2StrongEchelonForm` (and their `Assign` forms),
  `ModPowerOf2Determinant`, `ModPowerOf2Solve`, and `ModPowerOf2SmithNormalForm` (and its `Assign`
  form) traits, implemented for `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix`, and
  `ModPowerOf2Inverse` implemented for both. They work over the chain ring $\mathbb{Z}/2^k$ by
  elimination pivoting on the smallest 2-adic valuation, and `UnsignedMatrix<T>` supports
  exponents up to the width of `T`, including modulo $2^{64}$ for `u64`s. The Howell and strong
  echelon forms equal the general ones modulo $2^k$, the inverse exists exactly when the
  determinant is odd, and, unlike modulo a general composite number, every system can be solved.
- New `ModSmithNormalForm` and `ModSmithNormalFormAssign` traits, implemented for
  `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix`: the Smith normal form over
  $\mathbb{Z}/m$ for any modulus $m$, whose diagonal elements are $\gcd(d_i, m)$ for the integer
  Smith normal form's $d_i$, with 0 standing for $m$.
- New `ModPowerOf2Permanent` trait, implemented for `UnsignedMatrix<T>` and, in malachite-nz,
  `NaturalMatrix`, by value or by reference: the permanent modulo $2^k$ of a matrix whose elements
  are reduced. Modulo 2 it is the determinant, computed in polynomial time; otherwise the same
  structural reductions as for `Permanent` are followed by cofactor expansion or Glynn's formula,
  whose sum, $2^{n-1}$ times the permanent, is computed modulo $2^{k+n-1}$ and shifted, falling
  back to Ryser's formula when $2^{k+n-1}$ does not fit in the element type. `NaturalMatrix` uses
  single or double limbs when $2^k$ fits in them.
- New `ModPermanent` trait, implemented for `UnsignedMatrix<T>` and, in malachite-nz,
  `NaturalMatrix`, by value or by reference: the permanent modulo any $m$ of a matrix whose
  elements are reduced. Writing $m = 2^k q$ with $q$ odd, the permanent is found modulo $2^k$ as
  for `ModPowerOf2Permanent` and modulo $q$ with Glynn's formula, which needs half as many terms as
  Ryser's, and the two are combined by the Chinese remainder theorem. `NaturalMatrix` uses single
  or double limbs when $m$ fits in them.
- New `Permanent` trait, implemented in malachite-nz for `NaturalMatrix` (returning a `Natural`)
  and `IntegerMatrix` and in malachite-q for `RationalMatrix`, by value or by reference. Dense
  matrices use FLINT's algorithms (cofactor expansion, and Glynn's formula, on single words when the
  elements are small), but unlike FLINT's `fmpz_mat_permanent`, which fails above dimension 62, the
  permanent is always computed: zero, single-nonzero, and two-nonzero rows and columns and
  independent blocks are reduced first, each reduction in time linear in the dimension, so
  permutation, triangular, block-diagonal, and banded matrices of any size are cheap. The modular
  permanents share these reductions.
- New `DeterminantSign` trait, implemented in malachite-nz for `NaturalMatrix` and `IntegerMatrix`
  and in malachite-q for `RationalMatrix`, by value or by reference: the sign of the determinant
  as an `Ordering`. Dimension 2 uses `cmp_products`. For larger matrices whose elements are not
  small for their dimension, the sign is certified without computing the determinant: a
  floating-point LU decomposition of the equilibrated matrix yields a preconditioner, the matrix
  is multiplied by it exactly, and strict diagonal dominance of the product proves the sign. The
  determinant is computed only for small elements, or when the matrix is singular or too
  ill-conditioned for the certificate.

- `ShrRoundWithOrdering` and `ShrRoundWithOrderingAssign` for `Natural` and `Integer`, by value
  and by reference. Each takes, along with the shift and the rounding mode, the value's `Ordering`
  against an exact value it approximates, and rounds as though that exact value lay just above or
  below it; a value already rounded to an integer can then be rounded again to a coarser grid with
  no double-rounding error, in every rounding mode. Under `Nearest` this is Azurite's
  `shiftRightNearestTernary`, against which the oracle tests check it.
- `AddMul`, `AddMulAssign`, `SubMul`, and `SubMulAssign` for `IntegerMatrix` with an `Integer`
  scalar, and `AddMul` and `AddMulAssign` for `NaturalMatrix` with a `Natural` scalar, in every
  combination of value and reference: $A + cB$ and $A - cB$ element by element, for matrices of the
  same shape, special-casing $c = 0$, $1$, and $-1$. These are FLINT's `fmpz_mat_scalar_addmul_*`
  and `fmpz_mat_scalar_submul_*`. malachite-q's `RationalMatrix` gets `AddMul` and `SubMul` (and
  their `Assign` forms) with a `Rational` scalar in the same way.
- `Rank`, `Determinant` (returning an `Integer`), `SmithNormalForm`, `SmithNormalFormAssign`, and
  `ElementaryDivisors` for `NaturalMatrix`, by value or by reference, computed as for the
  `IntegerMatrix` with the same elements; and `From<&NaturalMatrix>` for `IntegerMatrix`.
- `DivExact` and `DivExactAssign` of `NaturalMatrix` by `Natural` and of `IntegerMatrix` by
  `Integer`, in every combination of value and reference, dividing every element by a scalar that
  divides it exactly, like FLINT's `fmpz_mat_scalar_divexact_fmpz`.
- `IntegerMatrix::determinant_bound`, `submatrix_determinant_bound`, and `solve_bounds`: Hadamard
  bounds for the determinant of a square matrix, for the determinants of all square submatrices of
  a matrix of any shape, and for the numerators and denominators of the solution of a linear
  system, identical to FLINT's `fmpz_mat_det_bound`, `fmpz_mat_det_bound_submatrix`, and
  `fmpz_mat_solve_bound` (computed, as in FLINT, with upper-bounding 30-bit floating-point
  magnitudes).
- New `SimilarityTransform` and `SimilarityTransformAssign` traits in malachite-base, implemented
  for `IntegerMatrix` and, in malachite-q, `RationalMatrix`, with the matrix and the scalar each by
  value or by reference, and `ModSimilarityTransform`, `ModPowerOf2SimilarityTransform`, and their
  `Assign` forms, implemented for `UnsignedMatrix<T>` and, in malachite-nz, `NaturalMatrix`, like
  FLINT's `fmpq_mat_similarity`, `nmod_mat_similarity`, and `fmpz_mod_mat_similarity`. All share one
  implementation over the ring of elements. The integer version is FLINT's `fmpz_mat_similarity`,
  which replaces a square matrix $A$ with $P^{-1}AP$, where $P$ is the identity matrix with $d$ in
  row $r$ in every column except $r - 1$ and $r$. That is what FLINT's code computes; its manual
  leaves out the exception for column $r - 1$. Unlike FLINT, Malachite panics if the matrix is not
  square, $r$ is not a row index, or (for the modular forms) an input is not reduced.
- New `CharacteristicPolynomial` trait in malachite-base, implemented for `IntegerMatrix` and
  `NaturalMatrix`, by value or by reference, returning an `IntegerPolynomial`, like FLINT's
  `fmpz_mat_charpoly`: closed formulas up to dimension 3, Berkowitz's division-free algorithm, or a
  multimodular algorithm (Danilevsky's method modulo word-sized primes, recombined by the Chinese
  remainder theorem), with the cutoff between the last two measured for Malachite rather than taken
  from FLINT. Also `IntegerMatrix::characteristic_polynomial_bound`, a bound on the coefficients
  identical to FLINT's `fmpz_mat_charpoly_bound`. In malachite-q, `RationalMatrix` implements it
  too, returning a `RationalPolynomial`, like FLINT's `fmpq_mat_charpoly`: the denominators are
  cleared and the integer characteristic polynomial is rescaled.
- New `ModPowerOf2CharacteristicPolynomial` trait in malachite-base, implemented for
  `UnsignedMatrix<T>` (returning an `UnsignedPolynomial<T>`) and `NaturalMatrix` (returning a
  `NaturalPolynomial`), by value or by reference: the characteristic polynomial modulo $2^k$, by
  reduction to Hessenberg form with pivots of smallest 2-adic valuation, in $O(n^3)$ ring
  operations, agreeing with FLINT's `fmpz_mod_mat_charpoly` modulo $2^k$.
- New `ComposeTruncated` and `ComposeTruncatedAssign` traits in malachite-base, implemented for
  `IntegerPolynomial`, `NaturalPolynomial`, and `RationalPolynomial` (in malachite-q) with either
  polynomial by value or by reference: composition of power series,
  $p(q(x)) \bmod x^n$, like FLINT's `fmpz_poly_compose_series`, with Horner's rule, the Brent–Kung
  algorithm (built on `IntegerMatrix` multiplication), and the near-linear algorithm of Kinoshita
  and Li, chosen by measured cutoffs; outer coefficients that cannot contribute are skipped, and
  monomial inner polynomials are handled directly.
- `UnsignedPolynomial<T>` multiplication and squaring modulo $2^k$ (`ModPowerOf2Mul`,
  `ModPowerOf2MulTruncated`, `ModPowerOf2Square`, `ModPowerOf2SquareTruncated`, and the
  compositions and Taylor shifts built on them) use number-theoretic transforms for long
  polynomials: exact products modulo one to six word primes, as few as $k$ and the length need,
  reconstructed by Garner's algorithm, in $O(n \log n)$ time. They overtake Karatsuba
  multiplication from about 512 coefficients for $k$ up to about 24 bits and are 2 to 6 times
  faster at 16384. Truncated compositions reuse the transforms of a factor they multiply by
  repeatedly (the inner polynomial, and in the Brent–Kung algorithm its power $q^m$), so that each
  such product costs two transforms rather than three.
- `UnsignedPolynomial<T>` multiplication and squaring modulo any $m$ (`ModMul`, `ModMulTruncated`,
  `ModSquare`, `ModSquareTruncated`, and the operations built on them, including those of
  `NaturalPolynomial`s modulo an $m$ that fits in a limb) use the same transforms for long
  polynomials, with each coefficient reconstructed modulo $m$, in $O(n \log n)$ time. Since
  Karatsuba multiplication modulo $m$ reduces every product, the transforms overtake it sooner, from
  about 230 to 900 coefficients, and are 2 to 5 times faster at 2048 and 3 to 12 times at 10000.
- New `ModPowerOf2ComposeTruncated` and `ModPowerOf2ComposeTruncatedAssign` traits in
  malachite-base, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` with either
  polynomial by value or by reference: composition of power series modulo $2^k$,
  $(p(q(x)) \bmod x^n) \bmod 2^k$, like FLINT's `nmod_poly_compose_series` with a power-of-2
  modulus, with Horner's rule, divide and conquer, and the Brent–Kung algorithm, chosen by
  measured cutoffs; `UnsignedPolynomial`s, and `NaturalPolynomial`s when $2^k$ fits in two limbs,
  are composed in wrapping word arithmetic, and otherwise the coefficients are kept reduced
  throughout.
- New `ModComposeTruncated` and `ModComposeTruncatedAssign` traits in malachite-base,
  implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`, with either polynomial and,
  for `NaturalPolynomial`, the modulus by value or by reference: composition of power series
  modulo any positive $m$, $(p(q(x)) \bmod x^n) \bmod m$, like FLINT's
  `nmod_poly_compose_series`, with Horner's rule, divide and conquer, and the Brent–Kung
  algorithm, chosen by measured cutoffs. `NaturalPolynomial`s with a modulus that fits in a limb
  are composed as `UnsignedPolynomial`s of limbs.
- New `ModInverseTruncated` and `ModPowerOf2InverseTruncated` traits in malachite-base,
  implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`, by value or by reference (and,
  for `NaturalPolynomial`, with the modulus by value or by reference): inversion of a power series
  modulo $m$ or $2^k$, keeping the first $n$ coefficients, like FLINT's `nmod_poly_inv_series` and
  `fmpz_mod_poly_inv_series`. They return `None` when the constant coefficient is not invertible,
  as `ModInverse` does. Short series are inverted coefficient by coefficient and longer ones by
  Newton's iteration, with middle products for words, which use number-theoretic transforms when
  long. `NaturalPolynomial`s with a modulus of one or two limbs are inverted in word arithmetic.
- New `ModDivTruncated`, `ModDivTruncatedAssign`, `CheckedModDivTruncated`,
  `ModPowerOf2DivTruncated`, `ModPowerOf2DivTruncatedAssign`, and `CheckedModPowerOf2DivTruncated`
  traits in malachite-base, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` with
  every combination of arguments by value or by reference: division of power series modulo $m$ or
  $2^k$, keeping the first $n$ coefficients, like FLINT's `nmod_poly_div_series` and
  `fmpz_mod_poly_div_series`. The plain forms panic when the divisor's constant coefficient is not
  invertible, and the checked forms return `None`. Short divisors are handled coefficient by
  coefficient and longer ones by the method of Karp and Markstein, with cutoffs measured for
  Malachite.
- New `ModDivRem`, `ModDivAssignRem`, `CheckedModDivRem`, `ModQuotient`, `ModQuotientAssign`,
  `CheckedModQuotient`, `ModRem`, `ModRemAssign`, and `CheckedModRem` traits in malachite-base, and
  their `ModPowerOf2` counterparts, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`
  with every combination of arguments by value or by reference: Euclidean division of polynomials
  modulo $m$ or $2^k$, like FLINT's `nmod_poly_divrem`, `nmod_poly_div`, and `nmod_poly_rem` and
  their `fmpz_mod_poly` counterparts. `NaturalPolynomial`s with a modulus that fits in one or two
  limbs are divided in word arithmetic. (`ModDiv` already names
  scalar modular division, so the quotient alone is `ModQuotient`.) The plain forms panic when the
  divisor is 0 or its leading coefficient is not invertible, and the checked forms return `None`.
  Two-coefficient quotients are found one term at a time and long divisors with at most six
  nonzero coefficients are divided by term by term; otherwise the quotient is found by dividing
  the reversed polynomials as power series, and the remainder with one truncated product.
- New `ModDivRemPrecomputed`, `ModDivAssignRemPrecomputed`, `ModQuotientPrecomputed`,
  `ModQuotientPrecomputedAssign`, `ModRemPrecomputed`, and `ModRemPrecomputedAssign` traits in
  malachite-base, and their `ModPowerOf2` counterparts, implemented for `UnsignedPolynomial<T>` and
  `NaturalPolynomial` with every combination of arguments by value or by reference: Euclidean
  division of polynomials modulo $m$ or $2^k$ with data precomputed from the divisor, like FLINT's
  `nmod_poly_divrem_newton_n_preinv`, `nmod_poly_div_newton_n_preinv`,
  `fmpz_mod_poly_divrem_newton_n_preinv`, and `fmpz_mod_poly_div_newton_n_preinv`, for dividing many
  polynomials by the same one. The data, the inverse of the reversed divisor as a power series, is
  shared by all six traits. A dividend no more than twice as long as the divisor takes one truncated
  product for the quotient and one for the remainder, and, unlike in FLINT, a longer dividend may be
  divided, a block at a time from the top. For `UnsignedPolynomial`s, long divisors with at most six
  nonzero coefficients are divided by term by term, and two-coefficient quotients sum each remainder
  coefficient exactly and reduce it once; modulo $2^k$ the arithmetic wraps and is reduced at the
  end. `NaturalPolynomial`s with a modulus of one or two limbs are divided in word arithmetic, as
  `UnsignedPolynomial`s.
- New `ModMulModPolynomial`, `ModMulModPolynomialAssign`, `ModMulModPolynomialPrecomputed`, and
  `ModMulModPolynomialPrecomputedAssign` traits in malachite-base, and their `ModPowerOf2`
  counterparts, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` with every
  combination of arguments by value or by reference: multiplication modulo a polynomial $f$, with
  coefficients modulo $m$ or $2^k$, like FLINT's `nmod_poly_mulmod`, `nmod_poly_mulmod_preinv`,
  `fmpz_mod_poly_mulmod`, and `fmpz_mod_poly_mulmod_preinv`. Both factors must already be reduced
  modulo $f$; unlike FLINT's `mulmod`, a factor of higher degree panics. The product is reduced by
  Euclidean division, and the precomputed forms take the data of `ModDivRemPrecomputed`, from
  `precompute_mod_div_rem_data`, so one precomputation serves division and multiplication alike.
- New `ModPowModPolynomial`, `ModPowModPolynomialAssign`, `ModPowModPolynomialPrecomputed`, and
  `ModPowModPolynomialPrecomputedAssign` traits in malachite-base, and their `ModPowerOf2`
  counterparts, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` with every
  combination of arguments by value or by reference: raising a polynomial to a `u64` power modulo a
  polynomial $f$, with coefficients modulo $m$ or $2^k$, like FLINT's `nmod_poly_powmod_ui_binexp`,
  `fmpz_mod_poly_powmod_ui_binexp`, and their `_preinv` versions. The base must already be reduced
  modulo $f$. Powers are found by binary exponentiation, and a base of $x$ is detected and raised by
  a sliding window that multiplies by powers of $x$ by shifting, as FLINT's `powmod_x` functions do.
  The precomputed forms take the data of `ModDivRemPrecomputed`.
- New `RemPrecomputed` and `RemPrecomputedAssign` traits in malachite-base, implemented for
  `IntegerPolynomial` and `RationalPolynomial` with every combination of arguments by value or by
  reference: remainders by a fixed divisor using precomputed powers of $x$ modulo it, like FLINT's
  `fmpz_poly_powers_precompute`/`fmpz_poly_rem_powers_precomp` and their `fmpq_poly` versions.
  The data is the `RemPrecomputedData` of malachite-nz. An `IntegerPolynomial` divisor must have
  leading coefficient 1 or $-1$ (FLINT's integer version is correct only for monic divisors);
  a `RationalPolynomial` divisor may be any nonzero polynomial, and its remainders are in lowest
  terms. Dividends at least twice as long as the divisor are reduced with the powers too.
- New `ModComposeModPolynomial`, `ModComposeModPolynomialAssign`,
  `ModComposeModPolynomialPrecomputed`, `ModComposeModPolynomialPrecomputedAssign`,
  `ModComposeModPolynomialPrecomputedPowers`, and
  `ModComposeModPolynomialPrecomputedPowersAssign` traits in malachite-base, and their `ModPowerOf2`
  counterparts, implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` with every
  combination of arguments by value or by reference: composing polynomials modulo a polynomial
  $h$, $f(g) \bmod h$, with coefficients modulo $m$ or $2^k$, like FLINT's `nmod_poly_compose_mod`
  and `fmpz_mod_poly_compose_mod` and their `_brent_kung_preinv` and `_brent_kung_precomp_preinv`
  versions. The inner polynomial must already be reduced modulo $h$; the outer one may have any
  degree. A short outer polynomial is composed by Horner's rule and a longer one by the Brent–Kung
  algorithm, with block size chosen from its length and the rows evaluated by rectangular
  splitting; the cutoff was tuned. The `Precomputed` forms take the data of `ModDivRemPrecomputed`,
  and the `PrecomputedPowers` forms precompute the powers of a fixed inner polynomial.
  `NaturalPolynomial`s with a word-sized modulus are composed with word-sized coefficients.
- New `CompositionalInverseTruncated`, `ModCompositionalInverseTruncated`, and
  `ModPowerOf2CompositionalInverseTruncated` traits in malachite-base: series reversion, the power
  series $q$ with $p(q(x)) \equiv x \bmod x^n$, like FLINT's `nmod_poly_revert_series`,
  `fmpz_poly_revert_series`, and `fmpq_poly_revert_series`. They are implemented, by value and by
  reference, for `UnsignedPolynomial<T>` and `NaturalPolynomial` modulo $m$ and modulo $2^k$ (FLINT
  has no `fmpz_mod_poly` version), for `IntegerPolynomial`, and, in malachite-q, for
  `RationalPolynomial`. They return `None` unless the constant coefficient is 0 and the coefficient
  of $x$ is a unit (1 or $-1$ over the integers), where FLINT throws. The fast Lagrange algorithm
  and Newton's iteration are both available; Newton's iteration is chosen at once when a modulus has
  a prime factor less than $n$ (always modulo $2^k$), and the cutoffs were measured: 2500 terms for
  words and integers, 8192 for multi-limb moduli, and, for rationals, Newton's iteration only from
  10 to 19 terms. Rational reversion keeps a common denominator as FLINT does, and integer inputs
  with coefficient of $x$ equal to $\pm 1$ are reverted over the integers. Moduli and powers of 2
  that fit in two limbs are handled in word arithmetic.
- Fast multipoint evaluation and products of linear factors. New `ModEvaluateManyPrecomputed` and
  `ModPowerOf2EvaluateManyPrecomputed` traits in malachite-base evaluate polynomials modulo $m$ or
  $2^k$ at a fixed set of points, using a subproduct tree of the points precomputed once, as FLINT's
  `_nmod_poly_tree_build` and `_nmod_poly_evaluate_nmod_vec_fast_precomp` do; the precomputed data
  also holds the inverses of the tree's nodes, so that each remainder down the tree is a truncated
  multiplication (20% to 37% faster from 4096 points on). The new `ModPowerOf2EvaluateMany` trait
  evaluates modulo $2^k$ at several points. `mod_evaluate_many` and `mod_power_of_2_evaluate_many`
  switch to the subproduct tree for long polynomials and many points; the switch depends on the
  polynomial's length, the number of points, and the modulus, and was measured. Modulo a word-sized
  $m$, FLINT's switch at a polynomial length of 32 is much too early, since Horner's rule with
  Shoup's multiplication, several points at a time, stays faster up to lengths in the thousands
  unless the top bit of $m$ is set. Modulo $2^k$, Horner's rule now runs several points at a time as
  well, which is about 1.4 times as fast for long polynomials. For `NaturalPolynomial`s, a modulus
  that fits in one or two limbs now goes through the word-sized code, where `Natural` arithmetic had
  been used. New `FromRoots`, `FromRationalRoots`, `ModFromRoots`, and `ModPowerOf2FromRoots` traits
  build the monic polynomial with given roots, like FLINT's `nmod_poly_product_roots_nmod_vec`,
  `fmpz_mod_poly_product_roots_fmpz_vec`, and `fmpz_poly_product_roots_fmpz_vec`: they are
  implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial` modulo $m$ and $2^k$, for
  `IntegerPolynomial` from `Integer` roots, and, in malachite-q, for `RationalPolynomial` from
  `Rational` roots, while `IntegerPolynomial::from_rational_roots` gives the primitive polynomial
  $\prod_i (q_i x - p_i)$, like `fmpz_poly_product_roots_fmpq_vec`.
- Polynomial GCDs, extended GCDs, and LCMs. New `ModGcd`, `ModGcdAssign`, `CheckedModGcd`,
  `ModExtendedGcd`, `CheckedModExtendedGcd`, `ModLcm`, `ModLcmAssign`, and `CheckedModLcm` traits in
  malachite-base, and `CheckedModPowerOf2Gcd`, `CheckedModPowerOf2ExtendedGcd`, and
  `CheckedModPowerOf2Lcm`, are implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`:
  monic GCDs, with minimal-degree cofactors, and monic LCMs modulo $m$ or $2^k$, like FLINT's
  `nmod_poly_gcd`, `nmod_poly_xgcd`, `fmpz_mod_poly_gcd`, and `fmpz_mod_poly_xgcd`. Short
  polynomials use Euclid's algorithm and long ones the half-GCD algorithm, as in FLINT's
  `gr_poly/hgcd.c`, at crossovers measured for each modulus size rather than FLINT's. Both divide
  only by invertible leading coefficients: for a composite $m$ the panicking functions panic and the
  checked ones return `None` when one is not, and modulo $2^k$, where FLINT has no GCD, only checked
  functions exist. `Gcd`, `GcdAssign`, `Lcm`, and `LcmAssign` are implemented for
  `IntegerPolynomial`, like `fmpz_poly_gcd` and `fmpz_poly_lcm`, choosing among the subresultant,
  heuristic, and multimodular algorithms as FLINT does, and, in malachite-q, `Gcd`, `GcdAssign`,
  `ExtendedGcd`, `Lcm`, and `LcmAssign` for `RationalPolynomial`, like `fmpq_poly_gcd`,
  `fmpq_poly_xgcd`, and `fmpq_poly_lcm`; the rational extended GCD uses a multimodular extended GCD
  over the integers that also yields the resultant, which is not exposed yet. The new oracle-test
  modes `mod_gcd`, `mod_power_of_2_gcd`, `polynomial_gcd`, and `rational_polynomial_gcd` check all
  of these against FLINT.
- Coprimality tests for polynomials, which FLINT does not have. New `ModCoprimeWith` and
  `ModPowerOf2CoprimeWith` traits in malachite-base are implemented for `UnsignedPolynomial<T>` and
  `NaturalPolynomial`: two polynomials are coprime modulo $m$ when $sa + tb \equiv 1$ for some $s$
  and $t$. Every input gets an answer, even for a composite $m$: when Euclid's algorithm meets a
  leading coefficient $c$ that is not invertible, $\gcd(c, m)$ splits $m$, and the polynomials are
  tested modulo both factors, so $m$ is never factored. Modulo $2^k$ only the coefficients' low bits
  matter, since 2 is nilpotent. `CoprimeWith` is implemented for `IntegerPolynomial` and, in
  malachite-q, `RationalPolynomial`, testing whether the GCD is 1.
- Gram-Schmidt orthogonalization. New `GramSchmidt` and `GramSchmidtAssign` traits in
  malachite-base, implemented in malachite-q for `RationalMatrix` by value or by reference, like
  FLINT's `fmpq_mat_gso`: each column of the result is the same column of the matrix minus its
  projections onto the earlier columns of the result, without normalization, and a column that
  depends on the earlier ones becomes 0. The result is FLINT's, but each column is first scaled to
  integers by the LCM of its denominators and the integral columns are orthogonalized without
  fractions, by exact divisions by Gram determinants. New `ModGramSchmidt` and
  `ModPowerOf2GramSchmidt` traits, which FLINT does not have, are implemented for
  `UnsignedMatrix<T>` and `NaturalMatrix`: they return `None` when a squared length they need to
  divide by is not invertible modulo $m$ or $2^k$, including when a nonzero column is orthogonal to
  itself, so no primality test is needed. One implementation serves every modulus; for a
  `NaturalMatrix`, moduli of one or two limbs use word arithmetic.
- Evaluation of polynomials at square matrices, through new implementations of existing traits:
  `ModEvaluate` and `ModPowerOf2Evaluate` for `UnsignedPolynomial<T>` at an `UnsignedMatrix<T>` and
  for `NaturalPolynomial` at a `NaturalMatrix`, like FLINT's `nmod_poly_evaluate_mat`, and, beyond
  FLINT, `Evaluate` for `IntegerPolynomial` at an `IntegerMatrix` and, in malachite-q, for
  `RationalPolynomial` at a `RationalMatrix`. Short polynomials and small matrices use Horner's
  rule and the rest the Paterson–Stockmeyer algorithm, with FLINT's threshold; Horner's rule starts
  from the leading coefficient times the matrix, saving a matrix multiplication. A
  `NaturalPolynomial` modulo a one-limb $m$ is evaluated with word arithmetic, and a
  `RationalPolynomial` by evaluating its integer numerator and dividing once.
- Composition of several polynomials with the same inner polynomial modulo a polynomial, through new
  implementations of existing traits: `ModComposeModPolynomial` and
  `ModComposeModPolynomialPrecomputed`, and their `ModPowerOf2` counterparts, for slices of
  `UnsignedPolynomial<T>` and of `NaturalPolynomial`, returning a `Vec`, like FLINT's
  `nmod_poly_compose_mod_brent_kung_vec_preinv` and
  `fmpz_mod_poly_compose_mod_brent_kung_vec_preinv`. The polynomials share the powers of the inner
  polynomial and a single matrix product, with a block size chosen from their total length; a single
  polynomial, or a few short ones, are composed one at a time, and, unlike FLINT, outer polynomials
  may be at least as long as the modulus polynomial.
- Touchard polynomials, whose coefficients are the Stirling numbers of the second kind. New
  `TouchardPolynomial` and `TouchardPolynomialTruncated` traits in malachite-base, in a new
  `polynomial::special` module, are implemented for `NaturalPolynomial`, like FLINT's
  `arith_stirling_number_2_vec`, which fills a row of the triangle. The three algorithms are FLINT's
  (the recurrence, with word-sized kernels while the numbers fit; a convolution for short prefixes;
  and a multimodular computation with the Chinese remainder theorem), with thresholds measured for
  Malachite, which keep the recurrence for longer rows than FLINT does. A new oracle-test mode,
  `arith_stirling_number_2_vec`, checks them against FLINT.
- Single Stirling numbers of the second kind. New `StirlingNumberOfTheSecondKind` and
  `CheckedStirlingNumberOfTheSecondKind` traits in malachite-base are implemented for the primitive
  unsigned types, and `StirlingNumberOfTheSecondKind` for `Natural`, like FLINT's
  `arith_stirling_number_2`. `Natural` uses FLINT's closed forms, word-sized recurrences, an
  alternating power sum, and a multimodular computation; when $n - k$ is small, a sum over the
  second-order Eulerian numbers, whose cost depends on $n - k$ alone, replaces FLINT's exponential
  generating function, with cutoffs measured for Malachite. The primitive versions use closed forms
  and a recurrence over the band of the triangle that the result depends on, which stops at the
  first overflow. A new oracle-test mode,
  `arith_stirling_number_2`, checks `Natural`'s against FLINT.
- Rising factorial polynomials $x(x + 1) \cdots (x + n - 1)$, whose coefficients are the unsigned
  Stirling numbers of the first kind. New `RisingFactorialPolynomial` and
  `RisingFactorialPolynomialTruncated` traits in malachite-base's `polynomial::special` module are
  implemented for `NaturalPolynomial`, like FLINT's `arith_stirling_number_1u_vec`, which fills a
  row of the triangle. The product is found by FLINT's binary splitting, with groups of factors
  expanded in double words as well as single words. A new oracle-test mode,
  `arith_stirling_number_1u_vec`, checks them against FLINT.
- Single unsigned Stirling numbers of the first kind. New `UnsignedStirlingNumberOfTheFirstKind`
  and `CheckedUnsignedStirlingNumberOfTheFirstKind` traits in malachite-base are implemented for the
  primitive unsigned types, and `UnsignedStirlingNumberOfTheFirstKind` for `Natural`, like FLINT's
  `arith_stirling_number_1u`. `Natural` expands only the needed part of the rising factorial by
  FLINT's binary splitting, and uses the second-order Eulerian numbers when $n - k$ is small, in
  place of FLINT's exponential generating function; the primitive versions use closed forms and a
  band recurrence, like the second kind. A new oracle-test mode, `arith_stirling_number_1u`, checks
  `Natural`'s against FLINT.
- Signed Stirling numbers of the first kind. New `FallingFactorialPolynomial` and
  `FallingFactorialPolynomialTruncated` traits in malachite-base are implemented for
  `IntegerPolynomial`, like FLINT's `arith_stirling_number_1_vec`, and new
  `StirlingNumberOfTheFirstKind` and `CheckedStirlingNumberOfTheFirstKind` traits are implemented
  for the primitive signed types, with `StirlingNumberOfTheFirstKind` for `Integer`, like
  `arith_stirling_number_1`. Both apply the signs $(-1)^{n + k}$ to the unsigned values. New
  oracle-test modes, `arith_stirling_number_1` and `arith_stirling_number_1_vec`, check them against
  FLINT.
- Stirling matrices: the `height`-by-`width` truncations of the Stirling triangles. New
  `UnsignedStirlingMatrixOfTheFirstKind`, `StirlingMatrixOfTheFirstKind`, and
  `StirlingMatrixOfTheSecondKind` traits in malachite-base are implemented for `NaturalMatrix` (the
  unsigned first kind and the second kind) and `IntegerMatrix` (the signed first kind), like
  FLINT's `arith_stirling_matrix_1u`, `arith_stirling_matrix_1`, and `arith_stirling_matrix_2`. The
  rows are filled in turn by the triangles' recurrences, as in FLINT. New oracle-test modes check
  all three against FLINT.
- Linear independence of vectors. New `AreLinearlyIndependent`, `ModAreLinearlyIndependent`, and
  `ModPowerOf2AreLinearlyIndependent` traits in malachite-base take a slice of vectors of one
  dimension. `AreLinearlyIndependent` (over the rationals) is implemented for `NaturalVector`,
  `IntegerVector`, and `RationalVector`, by the rank of the matrix whose rows are the vectors; the
  modular traits are implemented for `UnsignedVector<T>` and `NaturalVector`. The modulus need not
  be prime: vectors are independent modulo $m$ when no nontrivial combination over
  $\mathbb{Z}/m\mathbb{Z}$ vanishes, which is decided, without factoring $m$, from the Howell form
  of the vectors with an identity block appended; modulo $2^k$, it is decided by the rank modulo 2,
  computed in words.
- Affine independence of points. New `AreAffinelyIndependent`, `ModAreAffinelyIndependent`, and
  `ModPowerOf2AreAffinelyIndependent` traits in malachite-base take a slice of points, given as
  vectors of one dimension, and are implemented for the same types as their linear counterparts.
  The points are affinely independent when their differences from the simplest point (the one with
  the fewest bits, or, modulo $m$ or $2^k$, the most zero elements) are linearly independent; for
  `RationalVector`s, it is decided in homogeneous coordinates, by appending 1 to each point, which
  was measured to be faster for them. `NaturalVector`s modulo $2^k$ are first reduced modulo 2, into
  words, since for $k > 0$ points are affinely independent modulo $2^k$ exactly when they are
  modulo 2.
- New `Matrix::without_row_and_column` and `Matrix::into_without_row_and_column` methods, which
  delete one row and one column of a matrix, implemented for `UnsignedMatrix<T>`, `NaturalMatrix`,
  `IntegerMatrix`, and `RationalMatrix`.
- Minors, cofactors, and adjugates of square matrices. New `Minor`, `Cofactor`, and `Adjugate`
  traits in malachite-base are implemented for `IntegerMatrix`, `NaturalMatrix` (with `Integer`
  results), and `RationalMatrix`, and their `Mod` and `ModPowerOf2` counterparts for
  `UnsignedMatrix<T>` and `NaturalMatrix`, for any modulus. Each minor is a determinant of the
  matrix without one row and one column, and each element of the adjugate is a separate cofactor.
- Generalized cross products: the vector perpendicular to $n - 1$ given vectors of dimension $n$
  whose length is the volume of the parallelotope they span and which follows them in a positively
  oriented basis; in two dimensions it rotates a vector a quarter turn counterclockwise, and in
  three it is the cross product. New `GeneralizedCross`, `ModGeneralizedCross`, and
  `ModPowerOf2GeneralizedCross` traits in malachite-base take a slice of vectors and are
  implemented for the types with cross products: `IntegerVector` and `RationalVector`, and,
  modulo $m$ or $2^k$, `UnsignedVector<T>` and `NaturalVector`. Each element is a cofactor of the
  matrix whose rows are the vectors followed by a zero row; over the integers, the product is
  found from the nullspace of the vectors and a single cofactor, rational vectors have their
  denominators cleared first, and `NaturalVector`s are multiplied over the integers and reduced,
  which was measured to be faster than finding each cofactor modulo $m$ or $2^k$.
- New `ModDivExact`, `ModDivExactAssign`, `CheckedModDivExact`, and `ModDivisibleBy` traits in
  malachite-base, and their `ModPowerOf2` counterparts, implemented for `UnsignedPolynomial<T>` and
  `NaturalPolynomial`: exact division of polynomials modulo $m$ or $2^k$, like FLINT's
  `nmod_poly_divexact`, and divisibility testing, like `nmod_poly_divides` and
  `fmpz_mod_poly_divides`. `CheckedModDivExact` returns the quotient when the divisor divides the
  dividend and `None` otherwise, and `ModDivisibleBy` returns whether it does. Long exact quotients
  are found half from the bottom, as a power series, and half from the top.
- New `ModRemovePower`, `ModRemovePowerAssign`, `ModDivRoot`, and `ModDivRootAssign` traits in
  malachite-base, and their `ModPowerOf2` counterparts, implemented for `UnsignedPolynomial<T>` and
  `NaturalPolynomial`: removing the largest power of a polynomial factor modulo $m$ or $2^k$, like
  FLINT's `nmod_poly_remove` and `fmpz_mod_poly_remove`, and dividing by $x - c$, like
  `nmod_poly_div_root`, which also returns the value at $c$. Unlike FLINT's `remove`, which never
  returns for a constant factor, `ModRemovePower` panics for one.
- New `PseudoDivRem`, `PseudoDivAssignRem`, `PseudoDiv`, `PseudoDivAssign`, `PseudoRem`, and
  `PseudoRemAssign` traits in malachite-base, implemented for `IntegerPolynomial`: pseudo-division,
  like FLINT's `fmpz_poly_pseudo_divrem`, `fmpz_poly_pseudo_div`, and `fmpz_poly_pseudo_rem`. They
  return the least exponent $d$ with $\ell^d A = BQ + R$, by FLINT's basecase and divide-and-conquer
  algorithms, both of which find it.
- New `CheckedDivRem`, `CheckedRem`, `CheckedDivExact`, `DivRoot`, and `DivRootAssign` traits in
  malachite-base. `IntegerPolynomial` now implements `DivRem`, `DivAssignRem`, `CheckedDivRem`,
  `Div`, `DivAssign`, `CheckedDiv`, `Rem`, `RemAssign`, and `CheckedRem` with an `IntegerPolynomial`
  divisor, dividing when the quotient over the rationals has integer coefficients (like FLINT's
  `fmpz_poly_divrem` with `exact` set) and panicking, or returning `None`, otherwise; `DivExact`,
  `DivExactAssign`, `CheckedDivExact`, and `DivisibleBy` for exact division and divisibility, like
  `fmpz_poly_divexact` and `fmpz_poly_divides`; `RemovePower` and `RemovePowerAssign`, like
  `fmpz_poly_remove`; and `DivRoot` and `DivRootAssign`, dividing by $x - c$.
- New `MulMiddle` and `MulMiddleAssign` traits in malachite-base, implemented for
  `IntegerPolynomial` and `NaturalPolynomial` with every combination of arguments by value or by
  reference: the
  coefficients of $x^i$ for $\ell \leq i < h$ of a product, shifted down by $\ell$, like FLINT's
  `fmpz_poly_mulmid`, using the classical, Kronecker-substitution, Schönhage–Strassen, and FFT
  middle-product algorithms.
- New `InverseTruncated`, `DivTruncated`, `DivTruncatedAssign`, and `CheckedDivTruncated` traits
  in malachite-base, implemented for `IntegerPolynomial` with every combination of arguments by
  value or by reference: power series inversion, which returns `None` unless the constant
  coefficient is 1 or -1, and power series division, which panics, or returns `None`, unless the
  divisor's constant coefficient is nonzero and the quotient has integer coefficients; like
  FLINT's `fmpz_poly_inv_series` and `fmpz_poly_div_series`, with their basecase, Newton, and
  divide-and-conquer algorithms. The cutoffs between algorithms depend on the sizes of the
  coefficients, as measured, and division uses reversed polynomial division rather than inverting
  the divisor, since an inverse's coefficients grow even when the quotient's do not.
- `RationalPolynomial` now implements `DivRem`, `DivAssignRem`, `CheckedDivRem`, `Div`,
  `DivAssign`, `CheckedDiv`, `Rem`, `RemAssign`, and `CheckedRem` with a `RationalPolynomial`
  divisor, like FLINT's `fmpq_poly_divrem`, `fmpq_poly_div`, and `fmpq_poly_rem`; `DivExact`,
  `DivExactAssign`, `CheckedDivExact`, and `DivisibleBy`, like `fmpq_poly_divides`; `RemovePower`
  and `RemovePowerAssign`, like `fmpq_poly_remove`; and `InverseTruncated`, `DivTruncated`,
  `DivTruncatedAssign`, and `CheckedDivTruncated`, power series inversion and division, like
  `fmpq_poly_inv_series` and `fmpq_poly_div_series`, with cutoffs between algorithms as measured.
- `IntegerPolynomial` division by an `IntegerPolynomial` (`/`, `/=`, and `checked_div`) now
  computes only the quotient, by FLINT's quotient-only basecase and divide-and-conquer algorithms,
  rather than also computing the remainder.
- New `ModCharacteristicPolynomial` trait in malachite-base, implemented for `UnsignedMatrix<T>`
  (returning an `UnsignedPolynomial<T>`) and `NaturalMatrix` (returning a `NaturalPolynomial`), by
  value or by reference: the characteristic polynomial modulo any $m$, like FLINT's
  `nmod_mat_charpoly` and `fmpz_mod_mat_charpoly`. Small matrices use Berkowitz's algorithm and
  larger ones Danilevsky's method, with cutoffs measured for Malachite; power-of-2 moduli use the
  2-adic Hessenberg reduction; and where Danilevsky's method meets a pivot that is not invertible,
  large matrices are reduced to Hessenberg form with extended-GCD row operations, in $O(n^3)$
  operations, rather than falling back on Berkowitz's $O(n^4)$ algorithm. `NaturalMatrix` moduli of
  up to two limbs use the word-sized algorithm.
- By-reference forms of the widening vector and polynomial conversions: `From<&UnsignedVector<T>>`
  for `NaturalVector` and `IntegerVector`, `From<&NaturalVector>` for `IntegerVector`,
  `From<&UnsignedPolynomial<T>>` for `NaturalPolynomial` and `IntegerPolynomial`, and
  `From<&NaturalPolynomial>` for `IntegerPolynomial`, matching the narrowing conversions, which
  already took either.
- `FactoradicDigits` for `Natural`, dividing by successive single-limb bases and evaluating by
  Horner's rule.
- `tangent_numbers_prefix`, in `natural::number_theory::tangent_numbers`, which returns the first
  `len` tangent numbers $T_1, \ldots, T_{\mathrm{len}}$, the coefficients of the Taylor series of
  the tangent, as a `Vec<Natural>`. It uses Algorithm 4.3 of Brent and Zimmermann's _Modern
  Computer Arithmetic_, which needs only additions and multiplications by small numbers.
- `Natural::bernoulli_number_denominator`, the denominator of the Bernoulli number $B_n$, by the
  von Staudt–Clausen theorem (FLINT's `arith_bernoulli_number_denom`).
- `Integer::euler_number`, the Euler number $E_n$ (FLINT's `arith_euler_number`): for an even
  $n \geq 36$, the integer nearest to an enclosure of $2^{n+2} n!\, \beta(n+1) / \pi^{n+1}$, with
  Dirichlet's $\beta$ enclosed by its Euler product and $\pi$ by the Chudnovsky series, at a
  precision raised until only one integer fits. `euler_numbers_prefix`, in
  `integer::number_theory::euler_number`, returns $E_0, \ldots, E_{\mathrm{len}-1}$ by FLINT's
  multimodular algorithm (`arith_euler_number_vec`).

### malachite-q

- `<<` and `>>` (`Shl`, `ShlAssign`, `Shr`, and `ShrAssign`) by any primitive unsigned or signed
  type for `RationalMatrix`, with the matrix by value or by reference, multiplying or
  dividing every element by a power of 2 exactly; a negative amount shifts the other way.
- `RationalMatrix`, a matrix of `Rational`s with the same layout and interface as `IntegerMatrix`
  (FLINT's `fmpq_mat_t` layout, without the stride): the element and row/column constructors,
  `height`, `width`, `transpose`, `transpose_assign`, `Index`/`IndexMut` by `(row, column)`, `get`,
  `get_mut`, `Display`/`Debug` (such as `[1/2, -3/4; 5, 22/7]`), `FromStr` (elements need not be in
  lowest terms), `ToLatex` (elements as `\frac`s), `ToTypst` (elements as `frac`s), and serde
  support.
- `From<UnsignedMatrix<T>>` (for every primitive unsigned `T`), `From<NaturalMatrix>`, and
  `From<IntegerMatrix>` for `RationalMatrix`, each by value or by reference.
- `PartialEq` in both directions between `RationalMatrix` and each of `UnsignedMatrix<T>`,
  `NaturalMatrix`, and `IntegerMatrix`.
- `TryFrom<RationalMatrix>` and `TryFrom<&RationalMatrix>` for `UnsignedMatrix<T>`, `NaturalMatrix`,
  and `IntegerMatrix`, failing (with `UnsignedMatrixFromRationalMatrixError`,
  `NaturalMatrixFromRationalMatrixError`, or `IntegerMatrixFromRationalMatrixError`) when an element
  is not an integer, is negative (for the unsigned targets), or is too large for `T`; and the
  matching `ConvertibleFrom<&RationalMatrix>` impls.
- `rational_matrix::exhaustive` and `rational_matrix::random`, with the same generators as
  `IntegerMatrix`'s, including the `_from_iterator` forms.
- `Cross` and `CrossAssign` for 3-dimensional `RationalVector`s.
- `CheckedAbs` for `RationalVector`, returning the Euclidean norm as a `Rational` when it is
  rational, that is, when the numerator and denominator of the sum of the squares are both perfect
  squares.
- `Compose` and `ComposeAssign` for `RationalPolynomial`, like FLINT's `fmpq_poly_compose`: the
  outer polynomial is rescaled so that the inner one has an integer numerator, and the work is one
  integer composition, with reductions to lowest terms before and after it.
- `AddDot`, `SubDot`, `AddDotReversed`, `SubDotReversed`, and their `Assign` forms for `Rational`
  with `RationalVector`s, and `DotReversed` for `RationalVector`. Each vector is written over a
  common denominator, so that the products need one integer dot product and one reduction.
- The same ordered, distinct-element generators, random, striped, and exhaustive, for
  `RationalVector`: `random_ordered_unique_rational_vectors_with_dimension`,
  `exhaustive_ordered_unique_rational_vectors_with_dimension`, and the rest. The random ones are the
  counterparts of FLINT's `_fmpq_vec_randtest_uniq_sorted`.
- `EntrywiseMul` and `EntrywiseMulAssign` for `RationalVector`, with both vectors by value or by
  reference.
- `TaylorShift` and `TaylorShiftAssign` for `RationalPolynomial` by a `Rational`. A shift by $a/b$
  scales the numerator so that the shift is by the integer $a$, uses the integer Taylor shift, and
  scales back, followed by one reduction to lowest terms; a shift by an integer shifts only the
  numerator and needs no reduction.
- `RationalMatrix::reconstruct` and `reconstruct_ref`, which recover a rational matrix from a
  `NaturalMatrix` of residues modulo a `Natural` by rational reconstruction with a running
  denominator, like FLINT's `fmpq_mat_set_fmpz_mat_mod_fmpz`.
- `Solve` and `Inverse` for `RationalMatrix`, with the matrix by value or by reference. `solve`
  takes a `RationalMatrix` or `RationalVector` right-hand side, by value or by reference, and
  returns a solution of $AX = B$ or $Ax = b$, or `None` if there is none, for a matrix of any shape
  and rank: the denominators of each row are cleared and the integer system is solved as for
  `IntegerMatrix`, giving the unique solution when $A$ is square and nonsingular, as FLINT's
  `fmpq_mat_solve` does, and `fmpq_mat_can_solve`'s otherwise. `inverse` returns the inverse, or
  `None` for a singular matrix, like `fmpq_mat_inv`.
- By-reference forms of the widening vector and polynomial conversions: `From<&UnsignedVector<T>>`,
  `From<&NaturalVector>`, and `From<&IntegerVector>` for `RationalVector`, and
  `From<&UnsignedPolynomial<T>>`, `From<&NaturalPolynomial>`, and `From<&IntegerPolynomial>` for
  `RationalPolynomial`.
- `Rational::foer_digits`, like `digits` but marking which digits after the point repeat: the
  iterator, `RationalFoerDigits`, yields `FoerDigit`s, each a digit with flags saying whether it
  belongs to the repeating part and whether it starts a repetition of it. Where the repeating part
  begins is found from the denominator in advance (`non_repeating_len`, `is_terminating`), and its
  length is never computed, so the digits stay lazy.
- `Rational::to_digits`, `into_digits`, `to_power_of_2_digits`, and `into_power_of_2_digits` find
  where the repeating part begins from the denominator, and so detect its end by comparing with one
  saved remainder rather than storing every remainder of the expansion.
- `Rational::factoradic_digits`, which returns the factorial-number-system digits of the absolute
  value: those of the integer portion as a `Vec`, and those of the fractional portion, the
  coefficients of $1/2!$, $1/3!$, and so on, as a lazy iterator, `RationalFactoradicDigits`. Every
  expansion is finite, but it ends only at the least $k$ whose factorial the denominator divides,
  which may be very large. `Rational::from_factoradic_digits` reads such digits back.
- `Rational::bernoulli_number`, the Bernoulli number $B_n$ with $B_1 = -1/2$ (FLINT's
  `arith_bernoulli_number`): from a table below 35, and otherwise from the denominator and the
  integer nearest to an enclosure of $2 n!\, \zeta(n) / (2\pi)^n$ times it, like
  `Integer::euler_number`. `bernoulli_numbers_prefix`, in
  `rational::number_theory::bernoulli_number`, returns $B_0, \ldots, B_{\mathrm{len}-1}$ (FLINT's
  `arith_bernoulli_number_vec`), by Ramanujan's congruences below index 700 and by the multimodular
  algorithm above; `even_bernoulli_numbers_prefix` returns $B_2, B_4, \ldots, B_{2\,\mathrm{len}}$.
- `RationalPolynomial::bernoulli_polynomial` and `RationalPolynomial::euler_polynomial`, the
  Bernoulli and Euler polynomials $B_n(x)$ and $E_n(x)$ (FLINT's `arith_bernoulli_polynomial` and
  `arith_euler_polynomial`).

### malachite-float

- `BigExponentFloat`, a new floating-point type modeled on FLINT's `arf_t`: its exponent is an
  `Integer`, so it never overflows or underflows, and it stores no precision; its significand is
  exactly as long as the value needs. Every rounded operation takes a target precision and a
  `RoundingMode` (`_prec_round` and `_prec` forms, with `_ref`, `_val_ref`, `_ref_val`, `_ref_ref`,
  and `_assign` variants as for `Float`), and the plain operators (`+`, `-`, `*`, `<<`, `>>`, `-x`,
  `abs`) are exact. There is no negative zero, so the results whose sign `Float` takes from a
  signed zero are `NaN` instead: $x/0$, $0^y$ for a negative odd integer $y$, a logarithm to base
  1, and $\operatorname{acsch}(0)$. The type has
  - the basics: classification, `get_exponent`, `get_prec` (the significand's length),
    `significand`, `round_to_prec_round`, `can_round`, the constants (`Zero`, `One`, `Infinity`,
    `NaN`, ...), and exhaustive and random generators in `big_exponent_float::exhaustive` and
    `big_exponent_float::random`;
  - comparisons, plain and by absolute value, with `BigExponentFloat`, `Float`, `Natural`,
    `Integer`, `Rational`, `GaussianInteger`, `GaussianRational`, and the primitive types; a total
    order through `ComparableBigExponentFloat` and `ComparableBigExponentFloatRef`; and `min`,
    `max`, and their rounded and `Rational` forms;
  - conversions: exact `From` for `Float`, `Natural`, `Integer`, and the primitive types (only
    $-0.0$ loses its sign), `from_rational_prec_round` and the other rounded constructors, and
    conversions back to every one of those types, including `TryFrom<BigExponentFloat>` for `Float`
    and `Float::from_big_exponent_float_prec_round`, which rounds into `Float`'s exponent range;
    strings in every base (`Display`, `FromStr`, `ToSci`, `FromSciString`, `ToStringBase`,
    `FromStringBase`, binary, octal, and hexadecimal, `ToLatex`, and `ToTypst`); and serde support,
    through hexadecimal strings;
  - arithmetic: addition, subtraction, multiplication, division, squaring, reciprocals, the
    remainder, shifts, sums, products, dot products, `add_mul`, `sub_mul`, `mul_add_mul`, and
    `mul_sub_mul`, with `Rational` forms throughout; square, cube, and general roots and the
    reciprocal square root; integer and general powers (`pow`, `powr`, and the `Rational` and
    unsigned-base forms); `hypot`, `average`, `positive_difference`, rounding to an integer, the
    fractional part, and the Gaussian-unit operations;
  - the exponential functions and logarithms: $e^x$, $2^x$, $10^x$, their minus-one forms, `ln`,
    the logarithms to base 2, 10, a power of 2, a `BigExponentFloat`, or a `Rational`, the
    $\log(1+x)$ form of each, and `compound`;
  - the two real branches of the Lambert $W$ function (`lambert_w0` and `lambert_w_minus_1`, with
    `Rational` forms), those of the tree function (`tree_t0` and `tree_t_minus_1`), and the Wright
    omega function (`wright_omega`);
  - the arithmetic-geometric mean (`agm`, with `Rational` forms);
  - the trigonometric functions, their inverses, and `atan2`, each with `_pi` and `_with_period`
    forms and `Rational` forms, the hyperbolic functions and their inverses, and the Gudermannian
    function and its inverse (`gudermannian` and `inverse_gudermannian`, with `Rational` forms);
  - the gamma function, its reciprocal, and the logarithms of the gamma function and of its
    absolute value (`gamma`, `reciprocal_gamma`, `ln_gamma`, and `ln_abs_gamma`, with `Rational`
    forms); and
  - the constants of `Float`, from $\pi$ and $e$ to the Gelfond–Schneider constant.

  Huge exponents are always computed, never refused, but for some functions the time and memory grow
  with the exponent $E$ of the argument: $e^x$, $10^x$, their minus-one forms, $\sinh$, $\cosh$, and
  their reciprocals reduce $x$ using about $E$ bits of $\log 2$, the trigonometric functions use
  about $E$ bits of $\pi$, and general powers grow with the exponent of $y$. The documentation of
  each such function carries a warning.
- The Lambert $W$ function, the inverse of $we^w$, on both of its real branches: $W_0(x)$, the
  principal branch, with $W_0(x) \geq -1$ for $x \geq -1/e$, and $W_{-1}(x)$, the lower branch, with
  $W_{-1}(x) \leq -1$ for $-1/e \leq x < 0$. `Float` has `lambert_w0_prec_round`,
  `lambert_w0_prec`, and `lambert_w0_round`, with their `_ref` and `_assign` forms,
  `lambert_w0_rational_prec_round` and `lambert_w0_rational_prec` for a `Rational` argument, and the
  `LambertW0` and `LambertW0Assign` traits; `primitive_float_lambert_w0` and
  `primitive_float_lambert_w0_rational` give correctly rounded `f32` and `f64` results; and
  `lambert_w_minus_1` has the same forms throughout. `BigExponentFloat` has the `_prec_round` and
  `_prec` forms of both. The results are correctly rounded. The algorithm is a port of the one in
  [Azurite](https://github.com/mhogrefe/azurite), where it is formally verified: a candidate from
  Halley's iteration is certified by an enclosure from the mean value theorem, inside Ziv's loop.
  The special cases: $W_0(\pm0.0) = \pm0.0$, $W_0(\infty) = \infty$, $W_{-1}(\pm0.0) = -\infty$, and
  `NaN` outside the domain of each branch.
- The tree function $T(x) = -W(-x)$, a solution of $Te^{-T} = x$, on both of its real branches,
  named as in the Digital Library of Mathematical Functions: $T_0(x) \leq 1$ for $x \leq 1/e$, and
  $T_{-1}(x) \geq 1$ for $0 < x \leq 1/e$. `tree_t0` and `tree_t_minus_1` have the same forms as
  `lambert_w0` and `lambert_w_minus_1`, on `Float` (with the `TreeT0`, `TreeT0Assign`,
  `TreeTMinus1`, and `TreeTMinus1Assign` traits and the `primitive_float_tree_t0` and
  `primitive_float_tree_t_minus_1` functions) and on `BigExponentFloat`, and are correctly rounded.
  They are ports of Azurite's `treeT0PrecRound` and `treeTm1PrecRound`: the Lambert $W$ function of
  the negated argument, rounded in the opposite direction and negated. The special cases:
  $T_0(\pm0.0) = \pm0.0$, $T_0(-\infty) = -\infty$, $T_{-1}(\pm0.0) = \infty$, and `NaN` outside the
  domain of each branch.
- The Wright omega function $\omega(x) = W_0(e^x)$, the positive solution $y$ of $y + \ln y = x$,
  correctly rounded for every real $x$: `wright_omega`, with the same forms as `lambert_w0` on
  `Float` (including the `WrightOmega` and `WrightOmegaAssign` traits and the
  `primitive_float_wright_omega` functions) and on `BigExponentFloat`. The algorithm is a port of
  the one in Azurite: a Newton candidate for $y + \ln y = x$ verified by one enclosure of its
  residual, so that $e^x$ is not formed and a large $x$ costs about a logarithm, with one path added
  for a very negative $x$, where $\omega(x)$ is found from $e^x$ alone. The special cases:
  $\omega(\infty) = \infty$, $\omega(-\infty) = 0$, and $\omega(1) = 1$ exactly. A `Float` result
  underflows when $x$ is negative enough; the `BigExponentFloat` function never underflows, but
  its time and memory grow with the exponent of a negative argument, as those of `exp` do.
- The Gudermannian function $\operatorname{gd}(x) = \int_0^x \operatorname{sech} t\,dt =
  2\arctan(\tanh(x/2))$, correctly rounded. `Float` has `gudermannian_prec_round`,
  `gudermannian_prec`, and `gudermannian_round`, with their `_ref` and `_assign` forms,
  `gudermannian_rational_prec_round` and `gudermannian_rational_prec` for a `Rational` argument, and
  the `Gudermannian` and `GudermannianAssign` traits; `primitive_float_gudermannian` and
  `primitive_float_gudermannian_rational` give correctly rounded `f32` and `f64` results.
  `BigExponentFloat` has the `_prec_round` and `_prec` forms. The algorithm is a port of the one in
  [Azurite](https://github.com/mhogrefe/azurite): one rounding test for a tiny argument, $\pi/2$
  alone for a huge one, the alternating series of the arctangent of $\tanh(x/2)$ or $e^{-|x|}$
  when few terms suffice, and $2\arctan(\tanh(x/2))$ otherwise. The special cases:
  $\operatorname{gd}(\pm0.0) = \pm0.0$ and $\operatorname{gd}(\pm\infty) = \pm\pi/2$, rounded.
- The inverse Gudermannian function $\operatorname{gd}^{-1}(x) = \int_0^x \sec t\,dt =
  \ln((1+\sin x)/\cos x)$ for $|x| < \pi/2$, correctly rounded: `inverse_gudermannian`, with the
  same forms as `gudermannian` on `Float` (including the `InverseGudermannian` and
  `InverseGudermannianAssign` traits and the `primitive_float_inverse_gudermannian` functions) and
  on `BigExponentFloat`. It is a port of the one in Azurite: one rounding test for a tiny
  argument, and otherwise a sine and cosine computed together and one logarithm. Whether
  $|x| < \pi/2$ is decided exactly; outside the domain, which includes $\pm\infty$, the result
  is `NaN`, and $\operatorname{gd}^{-1}(\pm0.0) = \pm0.0$.
- The gamma function $\Gamma(x)$ and its reciprocal $1/\Gamma(x)$, correctly rounded, in the new
  `float::gamma` and `big_exponent_float::gamma` modules: `gamma` and `reciprocal_gamma`, with the
  same forms as `gudermannian` on `Float` (including the `Gamma`, `GammaAssign`, `ReciprocalGamma`,
  and `ReciprocalGammaAssign` traits and the `primitive_float_gamma`,
  `primitive_float_gamma_rational`, `primitive_float_reciprocal_gamma`, and
  `primitive_float_reciprocal_gamma_rational` functions) and on `BigExponentFloat`. They are ports
  of the ones in Azurite: the exact factorial for a positive integer that is not too large, one
  rounding test for a tiny argument, and otherwise the exponential of an enclosure of $\ln\Gamma$
  from Stirling's series, whose coefficients come from the tangent numbers, with the reflection
  formula for a negative argument. The special cases: $\Gamma(\pm0.0) = \pm\infty$ (as in MPFR),
  $\Gamma(\infty) = \infty$, and `NaN` at the negative integers and at $-\infty$; $1/\Gamma(\pm0.0)
  = \pm0.0$, $1/\Gamma(\infty) = 0.0$, and $1/\Gamma(x) = 0.0$ at the negative integers. A `Float`
  result overflows or underflows for an argument beyond about $\pm4.5\times10^7$; from $\pm2^{26}$
  on, that is decided without computing the value. A `BigExponentFloat` has no negative zero, so
  $\Gamma(0)$ is `NaN` there, and its functions never overflow or underflow, but their time and
  memory grow with the exponent of the argument. Where Azurite's loop has an iteration limit,
  Malachite's has none: no argument is known or expected at which $\Gamma(x)$ is exactly a rounding
  boundary, but if there were one, the function would not terminate on it.
- The logarithm of the gamma function, $\ln\Gamma(x)$ for $x > 0$, and the logarithm of its absolute
  value, $\ln|\Gamma(x)|$ for every $x$, together with the sign of $\Gamma(x)$, correctly rounded:
  `ln_gamma` and `ln_abs_gamma`, with the same forms as `gamma` on `Float` (including the `LnGamma`,
  `LnGammaAssign`, `LnAbsGamma`, and `LnAbsGammaAssign` traits and the `primitive_float_ln_gamma`,
  `primitive_float_ln_gamma_rational`, `primitive_float_ln_abs_gamma`, and
  `primitive_float_ln_abs_gamma_rational` functions) and on `BigExponentFloat`. The `ln_abs_gamma`
  functions return the sign as a `bool`, `true` for a positive $\Gamma(x)$, between the value and
  the `Ordering`. They are ports of the ones in Azurite, on the enclosure of $\ln\Gamma$ from
  Stirling's series that the gamma function already uses, with extra working precision next to the
  zeros 1 and 2 and the reflection formula $\ln|\Gamma(x)| = \ln(\pi/|\sin \pi x|) - \ln\Gamma(1-x)$
  for a negative argument. Unlike Azurite's, they take the logarithm of the exact factorial for a
  positive integer up to $4p + 1500$ at precision $p$, the bound up to which the gamma function
  takes the factorial itself; that is several times as fast there. The special cases:
  $\ln\Gamma(1) = \ln\Gamma(2) = 0$ exactly; $\ln\Gamma(\pm0.0) = \ln\Gamma(\infty) = \infty$;
  `ln_gamma` is `NaN` for a negative argument and at $-\infty$, even where $\Gamma$ is positive
  (MPFR's `mpfr_lngamma` gives a value there); `ln_abs_gamma` is $\infty$ at the negative integers
  and at $\pm\infty$, and agrees with MPFR's `mpfr_lgamma` everywhere, including the sign at $-0.0$,
  which is negative. Unlike the gamma function, these functions take a large argument cheaply: a
  `Float` result overflows only for an argument above about $2^{2^{30}-30.5}$. Like the gamma
  function's, their loops have no iteration limit.
- With the `std` feature, `Float::pi_prec_round` and `Float::ln_2_prec_round` keep, per thread, the
  most accurate approximation of their constant computed so far, and answer later requests at the
  same or a lower precision by rounding it, as MPFR does. The logarithms, the exponentials, and the
  trigonometric functions take these constants on every call, so they are faster: `ln` by a factor
  of 2.3 to 3, `exp` by 2 to 4, and `sin` by 1.5 to 2, at precisions from 53 to 5000 bits. Results
  do not change. The new `Float::clear_constant_cache` frees the memory that the cache takes;
  without `std` it does nothing, and nothing is cached.
- With the `std` feature, the gamma function and the functions related to it keep, per thread, the
  tangent numbers from which they make the coefficients of Stirling's series, instead of computing
  them again on every call. They are exact integers, so results do not change;
  `Float::clear_constant_cache` frees them too.
- The `f64` seeds of the Lambert $W$ and Wright omega functions now use the `libm` crate's `exp` and
  `log` instead of Malachite's correctly rounded `f64` functions, which are about a thousand times
  slower; a seed only steers the iteration, so results do not change. `lambert_w0`,
  `lambert_w_minus_1`, the tree functions, and `wright_omega` are about twice as fast at 53 bits.
  `libm`, already a dependency of the other crates, is now one of malachite-float too.
- `Float`'s internal `ExtendedFloat` type, which carried an extra exponent offset through the
  logarithms, the arithmetic-geometric mean, and $\log 2$, has been replaced by
  `BigExponentFloat`. Results and running times are unchanged.
- `Float::reciprocal_sqrt_rational_prec_round` and its `_ref` form now compute $\sqrt{1/x}$ with
  `sqrt_rational_prec_round`, since inverting a `Rational` is exact; results are unchanged, and the
  duplicated implementation is gone.
- `Float::agm_float_rational_prec_round`, `agm_float_rational_prec`, and `agm_float_rational_round`,
  with their `_val_ref`, `_ref_val`, `_ref_ref`, and `_assign` forms, which compute the
  arithmetic-geometric mean of a `Float` and a `Rational`, along with `Agm<Rational>` and
  `AgmAssign<Rational>` for `Float`, which round to the `Float`'s precision. (The two-`Rational`
  form is the existing `Float::agm_rational_prec_round`.) The special cases follow those of
  `agm_prec_round`: after `NaN` and the infinities, a zero argument gives $0.0$ even when the other
  argument is negative.
- The documentation of `Float`'s `agm` functions now gives the correct result for an infinite
  argument: $\text{AGM}(\infty, x) = \infty$ when $x > 0$. It had said `NaN` for every finite $x$,
  though the functions have always returned $\infty$.
- `Float::exp_x_minus_1_rational_prec_round`, `power_of_2_x_minus_1_rational_prec_round`, and
  `power_of_10_x_minus_1_rational_prec_round`, with their other forms, are much faster for a
  `Rational` $x$ with $|x| < 2^m$, where $m$ is `Float::MIN_EXPONENT`, too small for $e^x - 1$ to
  be bracketed between `Float`s.
  They used to sum the Taylor series in exact `Rational` arithmetic, whose denominators reach about
  $2^{30}$ bits (tens of seconds and several GB per call). Now $cx$ (with $c$ equal to 1, $\log 2$,
  or $\log 10$) is bracketed between two numbers with an unbounded exponent, and since $e^t - 1$
  lies in $(t, t + t^2]$, the result is the common rounding of two cheap bounds. The exact method
  remains as a fallback for the rare inputs the bracket cannot decide. Results are unchanged.
- `Float::power_of_10_x_minus_1_rational_prec_round`, with its other forms, no longer computes
  $10^n - 1$ in full for a positive integer $n$, which took about $3.3n$ bits (up to about $10^9$).
  It now calls `power_of_10_x_minus_1_prec_round` on $n$ as a `Float`, which computes $10^n$ only
  to a working precision above the target. Results are unchanged.
- `Float::log_base_float_base_1_plus_x_prec_round` and
  `Float::log_base_rational_base_1_plus_x_prec_round`, with their other forms, now delegate to
  `log_base_power_of_2_1_plus_x_prec_round` when the base is a power of 2. Previously, for an $x$
  such as $2^k$ their Ziv loop needed a working precision of about $k$ bits, so $x = 2^{2^{26}}$
  took gigabytes. Results are unchanged.
- `Float::sin_prec_round`, `Float::tan_prec_round`, and `Float::sin_cos_prec_round`, with their
  other forms, are much faster for a tiny $x$ with more bits than the target precision. Their
  small-input shortcut capped its error bound at the target precision plus 2, below the input's own
  precision, so the shortcut could decline and leave the general algorithm to work at about
  $-2\operatorname{EXP}(x)$ bits: for $x \approx 2^{-1.5 \cdot 10^7}$ with 77 bits, rounded to
  10 bits, that was about 0.6 seconds and hundreds of MB per call, and it is now a few microseconds.
  The bound is now capped as in the other functions' shortcuts, above the input's precision.
  Results are unchanged.
- Corrected formulas in the documentation of three `Float` constants: the golden ratio
  (`phi_prec_round` and `phi_prec`) is $(1+\sqrt{5})/2$, not $(1+\sqrt{2})/2$; `two_over_sqrt_pi`'s
  docs now render $2/\sqrt{\pi}$; and the series for the Prouhet–Thue–Morse constant now sums over
  the same index $n$ that its terms use.
- The documentation of `Float::catalans_constant_prec_round` and `catalans_constant_prec` (and of
  their `BigExponentFloat` counterparts) now states that Catalan's constant is irrational, linking
  to a Lean formalization of the proof, instead of saying that its irrationality is unproven.
- Corrected the rendering of $\pm$ and $\infty$ in the special cases documented for
  `Float::cot_with_period_prec_round` and its other forms.
- The documentation of the `_assign` forms of `Float::mul_add_mul_rational_prec_round`,
  `mul_add_mul_rational_prec`, and `mul_add_mul_rational_round`, and of their `mul_sub_mul_rational`
  counterparts, now describes the operation correctly (the second product is of a `Float` and a
  `Rational`, not of two `Float`s) and says correctly which arguments are taken by value and which
  by reference.
- The special cases documented for `Float::powr_prec_round` and its other forms now state that
  $\operatorname{powr}(1, \text{NaN}) = 1$, as the functions (and MPFR's `mpfr_powr`) compute.

## 0.14.0 — 2026-10-13

### Breaking and behavioral changes

- `malachite-nz` now contains `unsafe` code, in one module: the AVX2 instantiation of the FFT
  multiplication (`natural/arithmetic/mul/fft/avx2.rs`). The crate-level `forbid(unsafe_code)` has
  become `deny(unsafe_code)`, with `allow` on that module and on the two functions that enter it
  after checking the CPU. Everything else is unchanged.
- `exhaustive_vecs_with_last` and its `_min_length`, `_length_range`, `_length_inclusive_range`,
  and `_from_length_iterator` variants now step through the lengths with a `ruler_sequence`, as
  `exhaustive_vecs` does, instead of a `bit_distributor_sequence`, so the lengths grow
  logarithmically rather than as the cube root of the iteration number. The exhaustive polynomial
  generators (`exhaustive_unsigned_polynomials`, `exhaustive_natural_polynomials`,
  `exhaustive_integer_polynomials`, `exhaustive_rational_polynomials`, and their `_min_degree` and
  `_from_iterators` variants) change with them: half of their output is now constants. The
  bit-distributor rate generated many long polynomials whose coefficients were all 0s and 1s.
- The content and primitive part traits are now a single family in
  `malachite_base::num::arithmetic::traits`. `malachite_base::polynomial::Content`, `PrimitivePart`,
  `PrimitivePartAssign`, and `ContentAndPrimitivePart` are gone; `Content` and the plain
  `PrimitivePart`, `PrimitivePartAssign`, and `ContentAndPrimitivePart` live in
  `num::arithmetic::traits`, alongside the new `CanonicalPrimitivePart`,
  `CanonicalPrimitivePartAssign`, and `ContentAndCanonicalPrimitivePart`.
- `primitive_part`, `primitive_part_assign`, and `content_and_primitive_part` on `IntegerPolynomial`
  and `RationalPolynomial` no longer normalize the sign: they divide by the content and leave every
  coefficient's sign alone, so $p = \operatorname{cont}(p)\operatorname{pp}(p)$ exactly. The old
  behavior, with a non-negative leading coefficient as in FLINT's `fmpz_poly_primitive_part`, is
  now `canonical_primitive_part`, `canonical_primitive_part_assign`, and
  `content_and_canonical_primitive_part`. On `UnsignedPolynomial<T>` and `NaturalPolynomial` the two
  agree.
- The `CanonicalUnitIPow` docs now describe what the power of $i$ brings a number into as its
  *canonical Gaussian-unit form*: the Gaussian associate, under the units $\pm 1$ and $\pm i$ of the
  Gaussian integers, whose argument lies in $(-\pi/4, \pi/4]$. They used to call it the canonical
  unit form, which since 0.13.0 is 1 for every nonzero element of a field, so that for `Rational`,
  `GaussianRational`, and `Float` the two no longer agreed. The functions themselves are unchanged.
- `PrimitiveInt` now requires `BalancedModPowerOf2`, `PrimitiveUnsigned` requires it with a signed
  output, and `PrimitiveSigned` requires `BalancedModPowerOf2<Output = Self>` and
  `BalancedModPowerOf2Assign`, as they already required `BalancedMod`. A type outside Malachite that
  implements these traits must now implement the new ones too.
- `PrimitiveUnsigned` now requires `ModPowerOf2Sqrt<Output = Self>`, as it already required
  `ModPowerOf2Inverse`. A type outside Malachite that implements `PrimitiveUnsigned` must now
  implement it too.
- `PrimitiveUnsigned` now requires `ModPowerOf2AddMul`, `ModPowerOf2AddMulAssign`,
  `ModPowerOf2SubMul`, and `ModPowerOf2SubMulAssign`, as it already required `ModPowerOf2Mul`. A
  type outside Malachite that implements `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModAddMul`, `ModAddMulAssign`, `ModSubMul`, and
  `ModSubMulAssign`, as it already required `ModMul`. A type outside Malachite that implements
  `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModPowerOf2AbsSquared<Output = Self>`,
  `ModPowerOf2AbsSquaredAssign`, `ModAbsSquared<Self, Output = Self>`, and
  `ModAbsSquaredAssign<Self>`. A type outside Malachite that implements `PrimitiveUnsigned` must now
  implement them too.
- `PrimitiveUnsigned` now requires `ModProduct<Self, Self>` and `for<'a> ModProduct<&'a Self, Self>`.
  A type outside Malachite that implements `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModPowerOf2Product` and `for<'a> ModPowerOf2Product<&'a Self>`.
  A type outside Malachite that implements `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModSum<Self, Self>` and `for<'a> ModSum<&'a Self, Self>`. A
  type outside Malachite that implements `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModPowerOf2Sum` and `for<'a> ModPowerOf2Sum<&'a Self>`. A type
  outside Malachite that implements `PrimitiveUnsigned` must now implement them too.
- `PrimitiveUnsigned` now requires `ModAddMulShl`, `ModAddMulShlAssign`, `ModSubMulShl`, and
  `ModSubMulShlAssign`. A type outside Malachite that implements `PrimitiveUnsigned` must now
  implement them too.
- `PrimitiveUnsigned` now requires `ModPowerOf2AddMulShl`, `ModPowerOf2AddMulShlAssign`,
  `ModPowerOf2SubMulShl`, and `ModPowerOf2SubMulShlAssign`. A type outside Malachite that implements
  `PrimitiveUnsigned` must now implement them too.

### malachite-base

- `exhaustive_vecs_with_index_generator` and `exhaustive_vecs_with_last_with_index_generator`,
  which generate all [`Vec`]s, the second with its last element drawn from a different iterator
  than the rest, with the lengths stepped by a caller-supplied iterator of indices, such as a
  `bit_distributor_sequence`. `exhaustive_vecs` and `exhaustive_vecs_with_last` are these with a
  `ruler_sequence`.
- A `Vector` trait in `malachite_base::vector`, for what every vector type has in common, as
  `Polynomial` is for the polynomial types. It has an `Element` associated type and the methods
  `from_elements`, `from_owned_elements`, `zero`, `standard_basis_vector`, `to_elements`,
  `into_elements`, `elements_ref`, `dimension`, `is_zero`, `pivot`, `pivot_index`, `height_index`,
  `standard_basis_index`, `max_bits`, `sum_max_bits`, `push`, `set_dimension`, `set_zero`, and
  `sort`; the vector types implement these through the trait, so calling them takes `use
  malachite_base::vector::Vector;`. `zero(dimension)` returns the zero vector of a given dimension,
  like FLINT's `fmpz_vec_init`, and `standard_basis_vector(dimension, index)` returns the vector
  with a 1 at `index` and 0 elsewhere. `push` appends an element, like FLINT's `fmpz_vec_append`,
  and `set_dimension` truncates or pads with zeros, like `fmpz_vec_set_length`. `set_zero` sets
  every element to zero, keeping the dimension, like `_fmpz_vec_zero` and `_nmod_vec_zero`, and
  `is_zero` tests for the zero vector, like `_fmpz_vec_is_zero`. `sort` sorts the elements in
  ascending order, like `_fmpz_vec_sort` and `_fmpq_vec_sort`. `standard_basis_index` returns the
  index of the 1 in a standard basis vector, and `None` for any other vector. `height_index` returns
  the index of the first element of largest height, like FLINT's `_fmpz_vec_height_index`.
  `max_bits` returns the bit length of the height together with whether any element is negative, the
  two facts that FLINT's `_fmpz_vec_max_bits` combines into one signed count. `sum_max_bits` returns
  the bit lengths of the sum of the absolute values of the elements and of the height, like
  `_fmpz_vec_sum_max_bits`.
- A `ContentChained<T>` trait in `malachite_base::num::arithmetic::traits`, for the GCD of a value
  and the content of another, which accumulates the common content of several values one at a
  time.
- A `WideningElementProduct<T>` trait in `malachite_base::num::arithmetic::traits`, for the product
  of the elements of a vector as a value of a wider type `T`, so that it cannot overflow, with
  `to_widening_element_product` and `into_widening_element_product`.
- `ModPowerOf2ElementProduct` and `ModElementProduct` traits in
  `malachite_base::num::arithmetic::traits`, for the product of the elements of a vector modulo
  $2^k$ or modulo $m$, as a single element, with `to_` and `into_` forms. The elements must already
  be reduced.
- `ModPowerOf2ElementSum` and `ModElementSum` traits in `malachite_base::num::arithmetic::traits`,
  for the sum of the elements of a vector modulo $2^k$ or modulo $m$, as a single element, with
  `to_` and `into_` forms. The elements must already be reduced.
- An `OrdProductsNeg` trait in `malachite_base::num::comparison::traits`, whose associated function
  `cmp_products_neg(&a, &b, &c, &d)` compares $ab$ with $-cd$ (the sign of $ab + cd$) without
  computing the negative.
- An `OrdProductNeg` trait in `malachite_base::num::comparison::traits`, whose associated function
  `cmp_product_neg(&a, &b, &c)` compares $ab$ with $-c$ (the sign of $ab + c$) without computing
  the negative.
- An `OrdProducts` trait in `malachite_base::num::comparison::traits`, whose associated function
  `cmp_products(&a, &b, &c, &d)` compares $ab$ with $cd$ without computing the products unless
  cheaper checks cannot decide.
- An `OrdProduct` trait in `malachite_base::num::comparison::traits`, whose associated function
  `cmp_product(&a, &b, &c)` compares $ab$ with $c$ without computing the product unless cheaper
  checks cannot decide.
- `ModPowerOf2AbsSquared`, `ModPowerOf2AbsSquaredAssign`, `ModAbsSquared`, and `ModAbsSquaredAssign`
  traits in `malachite_base::num::arithmetic::traits`, for the squared absolute value modulo $2^k$
  or modulo $m$, implemented for every primitive unsigned type. For a real number this is the
  modular square; the traits are for types where it is not, such as vectors.
- `ModPowerOf2Dot` and `ModDot` traits in `malachite_base::num::arithmetic::traits`, for the dot
  product of two vectors modulo $2^k$ or modulo $m$. The elements must already be reduced.
- A `DotSign` trait in `malachite_base::num::arithmetic::traits`, for the sign of the dot product of
  two vectors, as its ordering against 0, without computing the dot product when it can be avoided.
- A `Dot` trait in `malachite_base::num::arithmetic::traits`, for the dot product of two vectors.
- An `ElementLcm` trait in `malachite_base::num::arithmetic::traits`, for the LCM of the elements
  of a vector, with `to_element_lcm` and `into_element_lcm`.
- An `ElementProduct` trait in `malachite_base::num::arithmetic::traits`, for the product of the
  elements of a vector, as a single element, with `to_element_product` and `into_element_product`.
- An `ElementSum` trait in `malachite_base::num::arithmetic::traits`, for the sum of the elements of
  a vector, as a single element, with `to_element_sum` and `into_element_sum`. It is distinct from
  `Sum`, which adds vectors to each other.
- An `L1Norm` trait in `malachite_base::num::arithmetic::traits`, for the $\ell^1$ norm of a value:
  the sum of the absolute values of the parts it is built from, such as the elements of a vector.
  It has `to_l1_norm`, `into_l1_norm`, and `l1_norm_significant_bits`, mirroring `Height`.
- `SelectCoordinates` and `SelectCoordinatesAssign` traits in `malachite_base::vector`, for
  selecting the coordinates of a vector by a list of indices, which may repeat and appear in any
  order, so that projection, permutation, and duplication of coordinates are all selections. The
  by-value and in-place forms move elements rather than cloning them wherever possible: strictly
  increasing indices are handled in place, and otherwise an element is cloned only once for each
  extra time it is selected. Implemented for `UnsignedVector<T>`.
- `UnsignedVector<T>`, a vector whose elements are primitive unsigned integers. Its `elements`
  field is public, since every [`Vec`] is a valid vector. It implements `Vector`, `Index` and
  `IndexMut`, and has conversions to and from strings (`(1, 2, 3)`, with `()` for the 0-dimensional
  vector), LaTeX and Typst, and serde. It does not implement `Ord`; the `ShortlexUnsignedVector`
  and `ShortlexUnsignedVectorRef` wrappers order vectors by dimension and then lexicographically.
  Generators: `exhaustive_unsigned_vectors`, `random_unsigned_vectors`, and
  `striped_random_unsigned_vectors`, each with a `_with_dimension` variant.
- `IntoIterator` (by value, by reference, and by mutable reference), `FromIterator`, and `Extend`
  for `UnsignedVector<T>`, so that a vector can be iterated over with `for`, collected from an
  iterator, and extended by one.
- `Height` for `UnsignedVector<T>`: the largest element, like FLINT's `_fmpz_vec_height`, with
  `height_significant_bits` like `_nmod_vec_max_bits`.
- `SignificantBits` for `UnsignedVector<T>`: the sum of the numbers of significant bits of the
  elements.
- `SignificantBits` for `UnsignedPolynomial<T>`: the sum of the numbers of significant bits of the
  coefficients.
- `random_unsigned_vectors_from_iterator` and
  `random_unsigned_vectors_with_dimension_from_iterator`, which take the elements of
  `UnsignedVector<T>`s from any iterator, for example one with bounded elements. The other
  `UnsignedVector<T>` generators are built on them.
- `ModPowerOf2` (by value and by reference), `ModPowerOf2Assign`, and `ModPowerOf2IsReduced` for
  `UnsignedVector<T>`, reducing every element modulo $2^k$ while keeping the dimension, and checking
  whether every element is less than $2^k$.
- `Rem`, `RemAssign`, `Mod`, and `ModAssign` for `UnsignedVector<T>` with a `T` modulus, reducing
  every element modulo $m$ and keeping the dimension; and `ModIsReduced<T>` for `UnsignedVector<T>`,
  checking whether every element is less than $m$.
- `ModPowerOf2Neg` (by value and by reference) and `ModPowerOf2NegAssign` for `UnsignedVector<T>`,
  negating every element modulo $2^k$.
- `ModAdd<_, T>` and `ModAddAssign<_, T>` for `UnsignedVector<T>`, in every combination of value
  and reference, adding two vectors of the same dimension modulo $m$.
- `ModSub<_, T>` and `ModSubAssign<_, T>` for `UnsignedVector<T>`, in every combination of value
  and reference, subtracting two vectors of the same dimension modulo $m$.
- `ModNeg<T>` (by value and by reference) and `ModNegAssign<T>` for `UnsignedVector<T>`, negating
  every element modulo $m$.
- `ModPowerOf2Add` and `ModPowerOf2AddAssign` for `UnsignedVector<T>`, in every combination of
  value and reference, adding two vectors of the same dimension modulo $2^k$.
- `ModPowerOf2Sub` and `ModPowerOf2SubAssign` for `UnsignedVector<T>`, in every combination of
  value and reference, subtracting two vectors of the same dimension modulo $2^k$.
- `PrimitivePartAssign`, `CanonicalPrimitivePart`, `CanonicalPrimitivePartAssign`, and
  `ContentAndCanonicalPrimitivePart` traits. The canonical primitive part is the primitive part in
  canonical unit form, as `CanonicalizeUnit` chooses it: for polynomials over the integers or
  rationals, the one with a non-negative leading coefficient; for vectors, the one whose first
  nonzero element is positive; for Gaussian integers and rationals, the one whose argument lies in
  $(-\pi/4, \pi/4]$.
- `Content`, `PrimitivePart`, `PrimitivePartAssign`, `ContentAndPrimitivePart`, and their canonical
  counterparts for `UnsignedVector<T>`, and the canonical ones for `UnsignedPolynomial<T>`.
- `CanonicalizeGaussianUnit` and `CanonicalizeGaussianUnitAssign`, which multiply a number by the
  power of $i$ that `CanonicalUnitIPow` finds, bringing it into canonical Gaussian-unit form; for a
  real number that is its absolute value. Implemented for the primitive integers and floats,
  `Natural`, `Integer`, `Rational`, `Float`, `GaussianInteger`, and `GaussianRational`. For
  `GaussianInteger` this is `canonicalize_unit`; for `GaussianRational` it is what
  `canonicalize_unit` did before 0.13.0.
- `CanonicalizeSign` and `CanonicalizeSignAssign`, which negate a value if it is negative; for a
  vector, "negative" means that its pivot is. Implemented for `IntegerVector` and `RationalVector`.
- `BalancedModPowerOf2` and `BalancedModPowerOf2Assign` traits in
  `malachite_base::num::arithmetic::traits`, the power-of-2 counterparts of `BalancedMod` and
  `BalancedModAssign`, as `ModPowerOf2` is of `Mod`. The balanced remainder modulo $2^k$ lies in
  $(-2^{k-1}, 2^{k-1}]$, with the tie positive, so it equals `balanced_mod` with modulus $2^k$.
  Implemented for the primitive integers, unsigned types returning the signed type of the same
  width; a result that does not fit, $2^{W-1}$, panics.
- `EntrywiseAbs`, `EntrywiseAbsAssign`, and `EntrywiseUnsignedAbs` traits in
  `malachite_base::num::arithmetic::traits`, which replace every entry of a value, such as every
  element of a vector, by its absolute value. They are separate from `Abs`, which for a vector
  would be its Euclidean length.
- `EntrywiseMax` and `EntrywiseMaxAssign` traits in `malachite_base::num::arithmetic::traits`, for
  the value whose every entry is the larger of the corresponding entries of two values, such as
  two vectors of the same dimension, and `EntrywiseMin` and `EntrywiseMinAssign` for the smaller.
  Implemented for `UnsignedVector<T>`, in every combination of value and reference.
- `EntrywiseShlRound`, `EntrywiseShlRoundAssign`, `EntrywiseShrRound`, and
  `EntrywiseShrRoundAssign` traits in `malachite_base::num::arithmetic::traits`, for shifting every
  entry of a vector and rounding each according to a `RoundingMode`. Unlike `ShlRound` and
  `ShrRound`, they return no `Ordering`, since entries may round in different directions.
- `ModPowerOf2Sqrt` trait in `malachite_base::num::arithmetic::traits`, for the least square root
  of a number modulo $2^k$, implemented for every primitive unsigned type by 2-adic Newton
  iteration on the odd part, following Azurite's `AzZModPow2.sqrt?`.
- `ModPowerOf2AddMul`, `ModPowerOf2AddMulAssign`, `ModPowerOf2SubMul`, and
  `ModPowerOf2SubMulAssign` traits in `malachite_base::num::arithmetic::traits`, for computing
  $x + yz$ and $x - yz$ modulo $2^k$, implemented for every primitive unsigned type. All three
  arguments must already be reduced.
- `AddMulShl`, `AddMulShlAssign`, `SubMulShl`, and `SubMulShlAssign` traits in
  `malachite_base::num::arithmetic::traits`, for computing $x + yz2^k$ and $x - yz2^k$, the scalar
  operations behind FLINT's `_fmpz_vec_scalar_addmul_si_2exp` and `_fmpz_vec_scalar_submul_si_2exp`.
- `ModPowerOf2AddMulShl`, `ModPowerOf2AddMulShlAssign`, `ModPowerOf2SubMulShl`, and
  `ModPowerOf2SubMulShlAssign` traits in `malachite_base::num::arithmetic::traits`, for computing
  $x + yz2^b$ and $x - yz2^b$ modulo $2^k$, implemented for every primitive unsigned type. All
  three arguments must already be reduced.
- `ModPowerOf2Product` trait in `malachite_base::num::arithmetic::traits`, for multiplying together
  the numbers in an iterator modulo $2^k$, like `Product`, for iterators of values or of
  references; implemented for every primitive unsigned type. Every number must already be reduced,
  and the product of no numbers is 1 reduced modulo $2^k$. It returns as soon as the partial
  product is zero, without examining the remaining numbers.
- `ModProduct` trait in `malachite_base::num::arithmetic::traits`, for multiplying together the
  numbers in an iterator modulo another number, like `Product`, for iterators of values or of
  references; implemented for every primitive unsigned type, reusing the data for multiplying
  modulo $m$. Every number must already be reduced, the modulus must be positive, the product of no
  numbers is 1 reduced modulo $m$, and it returns as soon as the partial product is zero.
- `ModSum` trait in `malachite_base::num::arithmetic::traits`, for adding up the numbers in an
  iterator modulo another number, like `Sum`, for iterators of values or of references; implemented
  for every primitive unsigned type. Every number must already be reduced, and the modulus must be
  positive.
- `ModPowerOf2Sum` trait in `malachite_base::num::arithmetic::traits`, for adding up the numbers
  in an iterator modulo $2^k$, like `Sum`, for iterators of values or of references; implemented
  for every primitive unsigned type. Every number must already be reduced.
- `ModAddMulShl`, `ModAddMulShlAssign`, `ModSubMulShl`, and `ModSubMulShlAssign` traits in
  `malachite_base::num::arithmetic::traits`, for computing $x + yz2^b$ and $x - yz2^b$ modulo $m$,
  implemented for every primitive unsigned type. All three arguments must already be reduced.
- `ModAddMul`, `ModAddMulAssign`, `ModSubMul`, and `ModSubMulAssign` traits in
  `malachite_base::num::arithmetic::traits`, for computing $x + yz$ and $x - yz$ modulo $m$,
  implemented for every primitive unsigned type. All three arguments must already be reduced.
- `EntrywiseDivRound` and `EntrywiseDivRoundAssign` traits in
  `malachite_base::num::arithmetic::traits`, for dividing every entry of a value, such as a vector,
  by a scalar and rounding each quotient according to a `RoundingMode`. Unlike `DivRound`, they
  return no `Ordering`, since entries may round in different directions.
- `ModPowerOf2Mul` and `ModPowerOf2MulAssign` of `UnsignedVector<T>` by a `T`, multiplying every
  element modulo $2^k$. The elements and the scalar must already be reduced.
- `ModPowerOf2AddMul`, `ModPowerOf2AddMulAssign`, `ModPowerOf2SubMul`, and
  `ModPowerOf2SubMulAssign` for `UnsignedVector<T>`, adding or subtracting a `T` multiple of one
  vector to or from another modulo $2^k$. The elements and the scalar must already be reduced.
- `ModPowerOf2AddMulShl`, `ModPowerOf2AddMulShlAssign`, `ModPowerOf2SubMulShl`, and
  `ModPowerOf2SubMulShlAssign` for `UnsignedVector<T>`, adding or subtracting a `T` multiple of one
  vector, shifted left, to or from another modulo $2^k$. The elements and the scalar must already
  be reduced.
- `ModPowerOf2ElementProduct` and `ModElementProduct` for `UnsignedVector<T>`: the product of the
  elements modulo $2^k$ or modulo $m$, as a `T`. The product of the 0-dimensional vector is 1,
  reduced, and it returns as soon as the partial product is zero.
- `ModPowerOf2AbsSquared` and `ModAbsSquared` for `UnsignedVector<T>`: the squared norm modulo $2^k$
  or modulo $m$, computed as the modular dot product of the vector with itself.
- `ModPowerOf2Dot` and `ModDot` for `UnsignedVector<T>`: the dot product modulo $2^k$ (a wrapping
  sum of wrapping products, masked once) or modulo $m$ (like FLINT's `_nmod_vec_dot`, the products
  summed exactly in one to three words and reduced once).
- `ModPowerOf2ElementSum` and `ModElementSum` for `UnsignedVector<T>`: the sum of the elements
  modulo $2^k$ or modulo $m$, as a `T`. The sum of the 0-dimensional vector is 0.
- `ModSum` for `UnsignedVector<T>`, for iterators of vectors or of references, with a `T`
  modulus: the entrywise sum modulo $m$ of vectors of the same dimension. An empty iterator
  panics.
- `ModPowerOf2Sum` for `UnsignedVector<T>`, for iterators of vectors or of references: the
  entrywise sum modulo $2^k$ of vectors of the same dimension. An empty iterator panics, since the
  dimension of its sum is unknown.
- `ModAddMulShl`, `ModAddMulShlAssign`, `ModSubMulShl`, and `ModSubMulShlAssign` for
  `UnsignedVector<T>`, adding or subtracting a `T` multiple of one vector, shifted left, to or from
  another modulo a `T`. The elements and the scalar must already be reduced.
- `ModAddMul`, `ModAddMulAssign`, `ModSubMul`, and `ModSubMulAssign` for `UnsignedVector<T>`,
  adding or subtracting a `T` multiple of one vector to or from another modulo a `T`, like FLINT's
  `_nmod_vec_scalar_addmul_nmod`. The elements and the scalar must already be reduced.
- `ModMul` and `ModMulAssign` of `UnsignedVector<T>` by a `T` modulo a `T`, multiplying every
  element modulo $m$ with the multiplication data for $m$ computed once, like FLINT's
  `_nmod_vec_scalar_mul_nmod`. The elements and the scalar must already be reduced.
- `ModPowerOf2Shl` and `ModPowerOf2ShlAssign` for `UnsignedVector<T>`, by any primitive unsigned
  type, shifting every element left modulo $2^k$. The elements must already be reduced.
- `ModShl` and `ModShlAssign` for `UnsignedVector<T>`, by any primitive unsigned type, modulo a
  `T`, computing $2^k \bmod m$ once and multiplying every element by it. The elements must already
  be reduced.
- `Shr` (by value and by reference) and `ShrAssign` for `UnsignedVector<T>`, by any primitive
  unsigned type, taking the floor of every element; shifting by at least `T::WIDTH` zeroes every
  element. There is no non-modular left shift, since it could overflow.
- `EntrywiseShrRound` (by value and by reference) and `EntrywiseShrRoundAssign` for
  `UnsignedVector<T>`, by any primitive unsigned type, rounding every element according to a
  `RoundingMode`.
- `DivExact` (by value and by reference) and `DivExactAssign` of `UnsignedVector<T>` by a `T`,
  dividing every element by a scalar that divides it exactly.
- `Div` (by value and by reference) and `DivAssign` of `UnsignedVector<T>` by a `T`, rounding every
  quotient down, and `EntrywiseDivRound` (by value and by reference) and `EntrywiseDivRoundAssign`
  by a `T`, rounding every quotient according to a `RoundingMode`.

### malachite-nz

- On x86 and x86_64, the FFT multiplication of large `Natural`s (and the FFT multiplication of
  `IntegerPolynomial`s) now detects AVX2 and FMA at run time and uses kernels compiled for them. The
  small-prime FFT depends on fused multiply-adds and vector rounding; a default `cargo build` for
  x86_64 enables neither, so every one of them had been a library call, which made the FFT several
  times slower than on aarch64. Such builds now run the same code twice compiled: once for the
  features the crate is built with and once for AVX2 and FMA, selecting the second when the CPU has
  them. Builds with `-C target-feature=+avx2,+fma` or `-C target-cpu=native`, builds without `std`
  (which provides the detection), and other architectures are unaffected. The FFT module is split
  into `fft/mod.rs` (contexts, tables, dispatch), `fft/body.rs` (the kernels), `fft/baseline.rs`
  and `fft/avx2.rs` (the vector primitives of each backend), and `fft/avx2_body.rs`, a generated
  copy of `body.rs` with `#[target_feature]` on every function, kept in sync by a test.
- The FFT's vector reductions into $[-n/2, n/2]$ and $[0, n)$, which had been computed one lane at
  a time with branches, now use vector compares and selects (`wide`'s `simd_gt`, `simd_lt`, and
  `select`), as FLINT does. Large multiplications are about 2% faster on aarch64. This raises the
  minimum `wide` version to 1.7.1, which is where that API appeared.
- `NaturalVector` and `IntegerVector`, with the same API as `UnsignedVector<T>`: public
  `elements`, the `Vector` trait, `Index`, strings, LaTeX, Typst, serde, `Shortlex*` wrappers, and
  exhaustive, random, and striped random generators.
- `IntoIterator` (by value, by reference, and by mutable reference), `FromIterator`, and `Extend`
  for `NaturalVector` and `IntegerVector`, so that a vector can be iterated over with `for`,
  collected from an iterator, and extended by one.
- `SelectCoordinates` (by value and by reference) and `SelectCoordinatesAssign` for `NaturalVector`
  and `IntegerVector`.
- `Height` and `HeightRef` for `NaturalVector` and `IntegerVector`: the largest absolute value of an
  element, like FLINT's `_fmpz_vec_height`. The height of the 0-dimensional vector is 0.
- `AbsSquared` for `NaturalVector`, `IntegerVector`, and `RationalVector`: the squared norm, the sum
  of the squares of the elements, as a `Natural` (for the natural and integer vectors) or a
  `Rational`. It is the dot product of the vector with itself, which squares each element rather
  than multiplying it by itself; the rational version works over a common denominator and reduces
  once.
- `DotSign` for `IntegerVector`, with as few multiplications as possible: the terms are split by
  sign, and an empty side, one term on each side (`Natural::cmp_products`), or bit lengths far
  enough apart decide without any product; otherwise the largest term is weighed against the dot
  product of the rest with `Integer::cmp_product_neg`.
- `DotSign` for `NaturalVector`: `Greater` exactly when some coordinate is nonzero in both vectors,
  found in one pass with no multiplication, following Azurite's `dotSign`.
- `Dot` for `NaturalVector` and `IntegerVector`, like FLINT's `_fmpz_vec_dot`, summing small products
  in a three-limb accumulator and the rest in limb buffers. The vectors must have the same
  dimension.
- `ElementLcm` for `NaturalVector` and `IntegerVector`: the LCM of the elements' absolute values,
  like FLINT's `_fmpz_vec_lcm`. The LCM of the 0-dimensional vector is 1, and it is 0, found as
  soon as a zero element is reached, if any element is 0.
- `ElementProduct` for `NaturalVector` and `IntegerVector`: the product of the elements, like
  FLINT's `_fmpz_vec_prod`, multiplied in a balanced tree and stopping at a zero element. The
  product of the 0-dimensional vector is 1.
- `Product<T>` and `Product<&T>` for `Natural`, for every unsigned primitive integer type `T`: the
  product of the integers in an iterator as a `Natural`, like FLINT's `_fmpz_ui_vec_prod`. Adjacent
  factors are multiplied as words while their product fits in one, the words are combined in a
  balanced tree, and it stops at a zero factor.
- `ContentChained` for `UnsignedVector<T>`, `NaturalVector`, `IntegerVector`, and `RationalVector`:
  the GCD of a given number and the elements, like FLINT's `_fmpz_vec_content_chained`, stopping as
  soon as it reaches 1.
- `WideningElementProduct<Natural>` for `UnsignedVector<T>`: the product of the elements as a
  `Natural`, through the `Product` above.
- `ModPowerOf2ElementProduct` and `ModElementProduct` for `NaturalVector`: the product of the
  elements modulo $2^k$ or modulo $m$, as a `Natural`, with the modulus by value or by reference.
  The product of the 0-dimensional vector is 1, reduced, and it returns as soon as the partial
  product is zero.
- `OrdProducts` and `OrdProductsNeg` for `Rational`, comparing $wx$ with $yz$ or $-yz$ without
  forming either product: after the signs, the eight numerator and denominator factors are screened
  by bit lengths and pairwise comparisons, following Azurite's AzRat `compareProducts`.
- `OrdProduct` and `OrdProductNeg` for `Rational`, comparing $xy$ with $z$ or $-z$ without reducing
  a product: after the signs, the six numerator and denominator factors are screened by bit
  lengths and pairwise comparisons before any multiplication, following Azurite's AzRat
  `compareProduct`.
- `OrdProducts` and `OrdProductsNeg` for `Integer`: the signs decide every case except two nonzero
  products of the same sign, which `Natural::cmp_products` decides, following Azurite's AzInt
  `compareProducts`.
- `OrdProduct` and `OrdProductNeg` for `Integer`: the signs decide every case except a nonzero product
  and $c$ of the same sign, which `Natural::cmp_product` decides, following Azurite's AzInt
  `compareProduct`.
- `OrdProducts` for `Natural`, deciding by a zero factor, by either pairing of the factors, or by the
  bit lengths before multiplying, following Azurite's `compareProducts`.
- `ModPowerOf2AbsSquared`, `ModPowerOf2AbsSquaredAssign`, `ModAbsSquared`, and `ModAbsSquaredAssign`
  for `Natural`, which are the modular squares.
- `OrdProduct` for `Natural`, deciding by a zero or unit factor, a factor at least $c$, or the bit
  lengths before multiplying, following Azurite's `compareProduct`.
- `ModPowerOf2AbsSquared` and `ModAbsSquared` for `NaturalVector`: the squared norm modulo $2^k$ or
  modulo $m$, computed as the modular dot product of the vector with itself.
- `ModPowerOf2Dot` and `ModDot` for `NaturalVector`, like FLINT's `_fmpz_mod_vec_dot`: word
  arithmetic when the modulus fits in a limb, and otherwise the exact dot product reduced once.
- `ModPowerOf2ElementSum` and `ModElementSum` for `NaturalVector`: the sum of the elements modulo
  $2^k$ or modulo $m$, as a `Natural`, with the modulus by value or by reference. The sum of the
  0-dimensional vector is 0.
- `ElementSum` for `NaturalVector` and `IntegerVector`: the sum of the elements, like FLINT's
  `_fmpz_vec_sum`. The sum of the 0-dimensional vector is 0.
- `L1Norm` for `NaturalVector` and `IntegerVector`: the sum of the absolute values of the elements,
  as a `Natural`. `l1_norm_significant_bits` adds the elements in two words while each fits in one,
  like FLINT's `_fmpz_vec_sum_max_bits`.
- `SignificantBits` for `NaturalVector` and `IntegerVector`: the sum of the numbers of significant
  bits of the elements.
- `SignificantBits` for `NaturalPolynomial` and `IntegerPolynomial`: the sum of the numbers of
  significant bits of the coefficients.
- `random_natural_vectors_from_iterator`, `random_integer_vectors_from_iterator`, and their
  `_with_dimension_from_iterator` variants, which take the elements from any iterator, for example
  one with bounded elements. The other `NaturalVector` and `IntegerVector` generators are built on
  them.
- `From<UnsignedVector<T>>` for `NaturalVector` and `IntegerVector`, and `From<NaturalVector>` for
  `IntegerVector`.
- `TryFrom<NaturalVector>` and `TryFrom<&NaturalVector>` for `UnsignedVector<T>`, failing with
  `UnsignedVectorFromNaturalVectorError` when an element is too large for `T`, and the matching
  `ConvertibleFrom<&NaturalVector>`.
- `TryFrom<IntegerVector>` and `TryFrom<&IntegerVector>` for `NaturalVector`, failing with
  `NaturalVectorFromIntegerVectorError` when an element is negative, and for `UnsignedVector<T>`,
  failing with `UnsignedVectorFromIntegerVectorError` when an element is negative or too large for
  `T`, each with the matching `ConvertibleFrom<&IntegerVector>`.
- `PartialEq` in both directions between `UnsignedVector<T>` and `NaturalVector`, between
  `UnsignedVector<T>` and `IntegerVector`, and between `NaturalVector` and `IntegerVector`.
- `ModPowerOf2` (by value and by reference) and `ModPowerOf2Assign` for `NaturalVector`, reducing
  every element modulo $2^k$. Unlike for `NaturalPolynomial`, elements that reduce to zero are
  kept, so the dimension is unchanged.
- `ModPowerOf2IsReduced` for `NaturalVector`, checking whether every element is less than $2^k$.
- `ModPowerOf2Neg` (by value and by reference) and `ModPowerOf2NegAssign` for `NaturalVector`,
  negating every element modulo $2^k$.
- `ModAdd` and `ModAddAssign` for `NaturalVector` with a `Natural` modulus, in every combination
  of value and reference, adding two vectors of the same dimension modulo $m$.
- `ModSub` and `ModSubAssign` for `NaturalVector` with a `Natural` modulus, in every combination
  of value and reference, subtracting two vectors of the same dimension modulo $m$.
- `ModNeg` and `ModNegAssign` for `NaturalVector` with a `Natural` modulus, in every combination of
  value and reference, negating every element modulo $m$.
- `ModPowerOf2Add` and `ModPowerOf2AddAssign` for `NaturalVector`, in every combination of value
  and reference, adding two vectors of the same dimension modulo $2^k$.
- `ModPowerOf2Sub` and `ModPowerOf2SubAssign` for `NaturalVector`, in every combination of value
  and reference, subtracting two vectors of the same dimension modulo $2^k$.
- `Rem`, `RemAssign`, `Mod`, and `ModAssign` for `NaturalVector` with a `Natural` modulus, in
  every combination of value and reference, reducing every element modulo $m$ and keeping the
  dimension; and `ModIsReduced<Natural>` for `NaturalVector`, checking whether every element is less
  than $m$.
- `Rem` and `Mod` for `NaturalVector` with a primitive unsigned modulus of type `T`, by value and by
  reference, returning the remainders as an `UnsignedVector<T>`.
- `Mod` for `IntegerVector` with a `Natural` modulus, in every combination of value and reference,
  reducing every element into $[0, m)$ and returning a `NaturalVector`, like FLINT's
  `_fmpz_vec_scalar_mod_fmpz`; and with a primitive unsigned modulus of type `T`, returning an
  `UnsignedVector<T>`, like `_fmpz_vec_get_nmod_vec`.
- `BalancedMod` for `NaturalVector` with a `Natural` modulus, in every combination of value and
  reference, reducing every element into $(-m/2, m/2]$ and returning an `IntegerVector`, like
  `_fmpz_vec_set_nmod_vec`.
- `BalancedMod` and `BalancedModAssign` for `IntegerVector` with an `Integer` modulus, in every
  combination of value and reference, reducing every element into $(-|m|/2, |m|/2]$, like FLINT's
  `_fmpz_vec_scalar_smod_fmpz`.
- `ModPowerOf2` for `IntegerVector`, by value and by reference, reducing every element into
  $[0, 2^k)$ and returning a `NaturalVector`, like FLINT's `_fmpz_vec_scalar_fdiv_r_2exp`; and
  `RemPowerOf2` and `RemPowerOf2Assign`, which keep each element's sign.
- `Rem` and `RemAssign` for `IntegerVector` with an `Integer` modulus, in every combination of value
  and reference, taking each element's truncating remainder.
- `NaturalVector::multi_crt` and `IntegerVector::multi_balanced_crt`, which combine one vector of
  residues per word-sized modulus into the vector of canonical or balanced representatives by the
  Chinese remainder theorem, doing the work that depends only on the moduli once. Like
  `Natural::multi_crt`, they return `None` for unusable moduli and require reduced residues. This
  is FLINT's `_fmpz_vec_multi_CRT_ui`.
- `Content`, `PrimitivePart`, `PrimitivePartAssign`, `ContentAndPrimitivePart`, and their canonical
  counterparts for `NaturalVector` and `IntegerVector`; the canonical ones for `NaturalPolynomial`,
  `IntegerPolynomial`, and `GaussianInteger`; and `PrimitivePartAssign` for `GaussianInteger`.
- `Neg` (by value and by reference) and `NegAssign` for `IntegerVector`.
- `Add` and `AddAssign` for `NaturalVector` and `IntegerVector`, in every combination of value and
  reference. The vectors must have the same dimension.
- `Sub` and `SubAssign` for `IntegerVector`, in every combination of value and reference. The
  vectors must have the same dimension.
- `BalancedModPowerOf2` for `Natural` (returning an `Integer`), `NaturalPolynomial` (returning an
  `IntegerPolynomial`), and `NaturalVector` (returning an `IntegerVector`); and `BalancedModPowerOf2`
  and `BalancedModPowerOf2Assign` for `Integer`, `IntegerPolynomial`, and `IntegerVector`. Each is
  `balanced_mod` with modulus $2^k$, computed by masking rather than dividing.
- `EntrywiseAbs` (by value and by reference) and `EntrywiseAbsAssign` for `IntegerVector`, like
  FLINT's `_fmpz_vec_scalar_abs`, and `EntrywiseUnsignedAbs`, which returns a `NaturalVector`.
- `EntrywiseMax` and `EntrywiseMaxAssign` for `NaturalVector` and `IntegerVector`, in every
  combination of value and reference, like FLINT's `_fmpz_vec_max` and `_fmpz_vec_max_inplace`;
  and `EntrywiseMin` and `EntrywiseMinAssign`, like `_fmpz_vec_min` and `_fmpz_vec_min_inplace`.
- `Mul` and `MulAssign` of `NaturalVector` by `Natural` and of `IntegerVector` by `Integer`, in
  every combination of value and reference, with the scalar on either side, like FLINT's
  `_fmpz_vec_scalar_mul_fmpz`.
- `AddMul` (by value and by reference) and `AddMulAssign` for `NaturalVector` and `IntegerVector`,
  adding a `Natural` or `Integer` multiple of one vector to another, in every combination of value
  and reference, like FLINT's `_fmpz_vec_scalar_addmul_fmpz`; and `SubMul` and `SubMulAssign` for
  `IntegerVector`, like `_fmpz_vec_scalar_submul_fmpz`. `RationalVector` has both `AddMul` and
  `SubMul`, with a `Rational` scalar.
- `ModPowerOf2Mul` and `ModPowerOf2MulAssign` of `NaturalVector` by `Natural`, in every
  combination of value and reference, multiplying every element modulo $2^k$. The elements and the
  scalar must already be reduced.
- `ModPowerOf2AddMul`, `ModPowerOf2AddMulAssign`, `ModPowerOf2SubMul`, and
  `ModPowerOf2SubMulAssign` for `NaturalVector`, adding or subtracting a `Natural` multiple of one
  vector to or from another modulo $2^k$, with the arguments in every combination of value and
  reference (with a borrowed receiver, all of them by reference). The elements and the scalar must
  already be reduced.
- `ModPowerOf2AddMulShl`, `ModPowerOf2AddMulShlAssign`, `ModPowerOf2SubMulShl`, and
  `ModPowerOf2SubMulShlAssign` for `NaturalVector`, adding or subtracting a `Natural` multiple of
  one vector, shifted left, to or from another modulo $2^k$, with the arguments in every
  combination of value and reference (with a borrowed receiver, all of them by reference). The
  elements and the scalar must already be reduced.
- `ModPowerOf2Product` and `ModProduct` for `UnsignedPolynomial<T>` and `NaturalPolynomial`, for
  iterators of polynomials or of references: the product modulo $2^k$ or modulo $m$. The product of
  none is the constant 1, reduced (the zero polynomial when the modulus is 1). Since nonzero
  polynomials can multiply to zero modulo a power of 2 or a composite number, it returns as soon as
  the partial product is zero, without examining the remaining polynomials. The coefficients must
  already be reduced.
- `ModPowerOf2Sum` and `ModSum` for `UnsignedPolynomial<T>` and `NaturalPolynomial`, for iterators
  of polynomials or of references: the sum modulo $2^k$ or modulo $m$, coefficient by coefficient.
  The summands may have different degrees, and the sum of none is zero. The coefficients must
  already be reduced.
- `Sum` for `NaturalVector`, `IntegerVector`, and `RationalVector`, for iterators of vectors or of
  references: the entrywise sum of vectors of the same dimension. Unlike `Sum` for numbers, an
  empty iterator panics, since the dimension of its sum is unknown.
- `ModSum` for `NaturalVector`, for iterators of vectors or of references and a `Natural` modulus
  by value or by reference: the entrywise sum modulo $m$ of vectors of the same dimension,
  reducing each entry once at the end. An empty iterator panics.
- `ModPowerOf2Sum` for `NaturalVector`, for iterators of vectors or of references: the entrywise
  sum modulo $2^k$ of vectors of the same dimension, reducing each entry once at the end. An empty
  iterator panics.
- `ModAddMulShl`, `ModAddMulShlAssign`, `ModSubMulShl`, and `ModSubMulShlAssign` for
  `NaturalVector`, adding or subtracting a `Natural` multiple of one vector, shifted left, to or
  from another modulo a `Natural`, with the arguments in every combination of value and reference
  (with a borrowed receiver, all of them by reference). The elements and the scalar must already be
  reduced.
- `ModAddMul`, `ModAddMulAssign`, `ModSubMul`, and `ModSubMulAssign` for `NaturalVector`, adding
  or subtracting a `Natural` multiple of one vector to or from another modulo a `Natural`, like
  FLINT's `_fmpz_mod_vec_scalar_addmul_fmpz_mod`, with the arguments in every combination of value
  and reference (with a borrowed receiver, all of them by reference). The elements and the scalar
  must already be reduced.
- `ModMul` and `ModMulAssign` of `NaturalVector` by `Natural` modulo `Natural`, in every
  combination of value and reference, with the multiplication data for the modulus computed once,
  like FLINT's `_fmpz_mod_vec_scalar_mul_fmpz_mod`. The elements and the scalar must already be
  reduced.
- `ModPowerOf2Shl` (by value and by reference) and `ModPowerOf2ShlAssign` for `NaturalVector`, by
  any primitive unsigned type, shifting every element left modulo $2^k$. The elements must already
  be reduced.
- `ModShl` and `ModShlAssign` for `NaturalVector`, by any primitive unsigned type, modulo a
  `Natural`, in every combination of value and reference, computing $2^k \bmod m$ once and
  multiplying every element by it. The elements must already be reduced.
- `Shl` (by value and by reference) and `ShlAssign` for `NaturalVector` and `IntegerVector`, by any
  primitive unsigned or signed type, shifting every element left, like FLINT's
  `_fmpz_vec_scalar_mul_2exp`; a negative amount shifts right, taking the floor.
- `Shr` (by value and by reference) and `ShrAssign` for `NaturalVector` and `IntegerVector`, by any
  primitive unsigned or signed type, taking the floor of every element, like FLINT's
  `_fmpz_vec_scalar_fdiv_q_2exp`.
- `EntrywiseShrRound` (by value and by reference) and `EntrywiseShrRoundAssign` for `NaturalVector`
  and `IntegerVector`, by any primitive unsigned or signed type, and `EntrywiseShlRound` and
  `EntrywiseShlRoundAssign` by any primitive signed type, rounding every element according to a
  `RoundingMode`; with `Down`, `entrywise_shr_round` is FLINT's `_fmpz_vec_scalar_tdiv_q_2exp`.
- `DivExact` and `DivExactAssign` of `NaturalVector` by `Natural` and of `IntegerVector` by
  `Integer`, in every combination of value and reference, dividing every element by a scalar that
  divides it exactly, like FLINT's `_fmpz_vec_scalar_divexact_fmpz`.
- `Div` and `DivAssign` of `NaturalVector` by `Natural` and of `IntegerVector` by `Integer`, in
  every combination of value and reference, rounding every quotient as the scalar `/` does (down for
  `Natural`, toward zero for `Integer`), like FLINT's `_fmpz_vec_scalar_tdiv_q_fmpz`.
- `ModPowerOf2Sqrt` for `Natural`, by value and by reference: the least square root modulo $2^k$,
  or `None` for a non-square, by 2-adic Newton iteration on the odd part, following Azurite's
  `AzZModPow2.sqrt?`; powers up to the limb width use the primitive implementation.
- `ModPowerOf2AddMul`, `ModPowerOf2AddMulAssign`, `ModPowerOf2SubMul`, and
  `ModPowerOf2SubMulAssign` for `Natural`, taking the arguments in every combination of value and
  reference (with a borrowed receiver, all of them by reference); powers up to the limb width use
  the primitive implementation.
- `AddMulShl`, `AddMulShlAssign`, `SubMulShl`, and `SubMulShlAssign` for `Integer`, taking the
  arguments in every combination of value and reference (with a borrowed receiver, all of them by
  reference).
- `AddMulShl` and `AddMulShlAssign` for `Natural`, taking the arguments in every combination of
  value and reference (with a borrowed receiver, all of them by reference).
- `AddMulShl`, `AddMulShlAssign`, `SubMulShl`, and `SubMulShlAssign` for `Rational`, taking the
  arguments in every combination of value and reference (with a borrowed receiver, all of them by
  reference).
- `AddMulShl`, `AddMulShlAssign`, `SubMulShl`, and `SubMulShlAssign` for `IntegerVector`, adding
  or subtracting an `Integer` multiple of one vector, shifted left, to or from another, like FLINT's
  `_fmpz_vec_scalar_addmul_si_2exp` and `_fmpz_vec_scalar_submul_si_2exp`, with the arguments in
  every combination of value and reference (with a borrowed receiver, all of them by reference).
- `AddMulShl` and `AddMulShlAssign` for `NaturalVector`, adding a `Natural` multiple of one vector,
  shifted left, to another, with the arguments in every combination of value and reference (with a
  borrowed receiver, all of them by reference).
- `AddMulShl`, `AddMulShlAssign`, `SubMulShl`, and `SubMulShlAssign` for `RationalVector`, adding
  or subtracting a `Rational` multiple of one vector, shifted left, to or from another, with the
  arguments in every combination of value and reference (with a borrowed receiver, all of them by
  reference).
- `ModPowerOf2AddMulShl`, `ModPowerOf2AddMulShlAssign`, `ModPowerOf2SubMulShl`, and
  `ModPowerOf2SubMulShlAssign` for `Natural`, taking the arguments in every combination of value
  and reference (with a borrowed receiver, all of them by reference). Only the low $k - b$ bits of
  the product are computed, and powers up to the limb width use the primitive implementation.
- `ModPowerOf2Product` for `Natural`, for iterators of values or of references; powers up to the
  limb width use the primitive implementation, and larger ones reduce after every multiplication
  with the low-half `mod_power_of_2_mul`, returning as soon as the partial product is zero.
- `ModProduct` for `Natural`, for iterators of values or of references and a modulus by value or by
  reference; moduli that fit in a limb use the primitive implementation, and larger ones reduce
  after every multiplication, reusing the data for multiplying modulo $m$ and returning as soon as
  the partial product is zero.
- `ModSum` for `Natural`, for iterators of values or of references and a modulus by value or by
  reference; moduli that fit in a limb use the primitive implementation, and larger ones reduce the
  exact sum once at the end.
- `ModPowerOf2Sum` for `Natural`, for iterators of values or of references; powers up to the limb
  width use the primitive implementation, and larger ones reduce the exact sum once at the end.
- `ModAddMulShl`, `ModAddMulShlAssign`, `ModSubMulShl`, and `ModSubMulShlAssign` for `Natural`,
  taking the arguments in every combination of value and reference (with a borrowed receiver, all of
  them by reference); moduli that fit in a limb use the primitive implementation.
- `ModAddMul`, `ModAddMulAssign`, `ModSubMul`, and `ModSubMulAssign` for `Natural`, taking the
  arguments in every combination of value and reference (with a borrowed receiver, all of them by
  reference); moduli that fit in a limb use the primitive implementation.
- `EntrywiseDivRound` and `EntrywiseDivRoundAssign` of `NaturalVector` by `Natural` and of
  `IntegerVector` by `Integer`, in every combination of value and reference, rounding every quotient
  according to a `RoundingMode`; with `Floor`, this is FLINT's `_fmpz_vec_scalar_fdiv_q_fmpz`.

### malachite-q

- `RationalVector`, with the same API as `NaturalVector`. Its elements are held entrywise, each a
  `Rational` in lowest terms, as in FLINT's `fmpq_vec`, rather than over a common denominator.
  `to_numerators_and_denominator` gives the common-denominator form, with the least common
  multiple of the denominators, and `from_numerators_and_denominator` converts back.
- `IntoIterator` (by value, by reference, and by mutable reference), `FromIterator`, and `Extend`
  for `RationalVector`, so that a vector can be iterated over with `for`, collected from an
  iterator, and extended by one.
- `SelectCoordinates` (by value and by reference) and `SelectCoordinatesAssign` for
  `RationalVector`.
- `Height` and `HeightRef` for `RationalVector`: the largest height of an element, like FLINT's
  `_fmpq_vec_max_height`. The height of the 0-dimensional vector is 0.
- `ElementProduct` for `RationalVector`: the product of the elements, as a `Rational`, multiplied
  in a balanced tree and stopping at a zero element. The product of the 0-dimensional vector is 1.
- `DotSign` for `RationalVector`: two-dimensional vectors through `Rational::cmp_products_neg`;
  otherwise the terms are split by sign, and an empty side, one term on each side, or sizes far
  enough apart decide without any product; only then are the vectors written as integer numerators
  over common denominators, whose dot product's sign `IntegerVector::dot_sign` finds.
- `Dot` for `RationalVector`, like FLINT's `_fmpq_vec_dot`: each vector is written as integer
  numerators over a common denominator, so that one integer dot product and one reduction replace a
  reduction per pair.
- `RationalVector::into_numerators_and_denominator`, the consuming form of
  `to_numerators_and_denominator`, which scales each numerator in place.
- `ElementSum` for `RationalVector`: the sum of the elements, as a `Rational`. The sum of the
  0-dimensional vector is 0.
- `L1Norm` for `RationalVector`: the sum of the absolute values of the elements, as a `Rational`.
- `SignificantBits` for `RationalVector`: the sum of the numbers of significant bits of the
  elements, each counting the bits of its numerator and denominator, as for `Rational`.
- `SignificantBits` for `RationalPolynomial`: the sum of the numbers of significant bits of the
  coefficients, each in lowest terms, so that a polynomial agrees with the `RationalVector` of its
  coefficients.
- `random_rational_vectors_from_iterator` and
  `random_rational_vectors_with_dimension_from_iterator`, which take the elements of
  `RationalVector`s from any iterator, for example one with bounded elements. The other
  `RationalVector` generators are built on them.
- `From<UnsignedVector<T>>`, `From<NaturalVector>`, and `From<IntegerVector>` for
  `RationalVector`.
- `TryFrom<RationalVector>` and `TryFrom<&RationalVector>` for `IntegerVector`, failing with
  `IntegerVectorFromRationalVectorError` when an element is not an integer; for `NaturalVector`,
  failing with `NaturalVectorFromRationalVectorError` when an element is negative or not an
  integer; and for `UnsignedVector<T>`, failing with `UnsignedVectorFromRationalVectorError` when an
  element is negative, not an integer, or too large for `T`. Each comes with the matching
  `ConvertibleFrom<&RationalVector>`.
- `PartialEq` in both directions between `RationalVector` and each of `UnsignedVector<T>`,
  `NaturalVector`, and `IntegerVector`.
- `Content`, `PrimitivePart`, `ContentAndPrimitivePart`, `CanonicalPrimitivePart`, and
  `ContentAndCanonicalPrimitivePart` for `RationalVector`, whose content is the GCD of the
  numerators over the common denominator and whose primitive part is an `IntegerVector`; and the
  canonical ones for `RationalPolynomial` and `GaussianRational`.
- `Neg` (by value and by reference) and `NegAssign` for `RationalVector`.
- `Add` and `AddAssign` for `RationalVector`, in every combination of value and reference. The
  vectors must have the same dimension.
- `Sub` and `SubAssign` for `RationalVector`, in every combination of value and reference. The
  vectors must have the same dimension.
- `EntrywiseAbs` (by value and by reference) and `EntrywiseAbsAssign` for `RationalVector`.
- `EntrywiseMax`, `EntrywiseMaxAssign`, `EntrywiseMin`, and `EntrywiseMinAssign` for
  `RationalVector`, in every combination of value and reference.
- `Mul` and `MulAssign` of `RationalVector` by `Rational`, in every combination of value and
  reference, with the scalar on either side.
- `Div` and `DivAssign` of `RationalVector` by `Rational`, in every combination of value and
  reference, dividing every element by the scalar; dividing by zero panics.
- `Shl`, `ShlAssign`, `Shr`, and `ShrAssign` for `RationalVector`, with every unsigned and signed
  primitive integer shift amount, taking the vector by value or by reference. `Shl` multiplies
  every element by a power of 2 and `Shr` divides by one; a negative amount shifts the other way.

## 0.13.0 — 2026-10-06

### Breaking and behavioral changes

- `Debug` for `GaussianInteger`, `GaussianRational`, `UnsignedPolynomial<T>`, `NaturalPolynomial`,
  `IntegerPolynomial`, and `RationalPolynomial` is now the same as `Display`, as it already was for
  `Natural`, `Integer`, and `Rational`, so that a `Vec` of them is written as, for example,
  `[x^2-3*x+2, 0, -5]` rather than as a list of structs. They used to derive `Debug`, which wrote
  out the fields, as in `GaussianInteger { real: 2, imaginary: -3 }`. `Float` is unchanged.
- `Rational::to_height`, `Rational::into_height`, and `Rational::height_significant_bits` are no
  longer inherent methods; they are now the methods of the new `Height` trait, which several other
  types also implement. Code that calls them needs
  `use malachite_base::num::arithmetic::traits::Height;`, and nothing else changes — the
  signatures and the results are the same.
- `canonicalize_unit` and `canonicalize_unit_assign` now return 1 for every unit of a field: a
  nonzero `Rational` or `GaussianRational`, and a finite nonzero `Float`, `f32`, or `f64` (a `Float`
  keeping its precision). They used to return the absolute value, or, for a `GaussianRational`,
  the associate rotated by a power of $i$. `CanonicalizeUnit` now means the canonical associate
  under the units of the type's ring, and in a field every nonzero element is a unit. Values that
  are not units are unchanged in behavior: zero stays zero, the infinities become $\infty$, and NaN
  stays NaN. `CanonicalUnitIPow` is unchanged.

### malachite-base

- A new `ToLatex` trait, for converting a value to a LaTeX math-mode fragment, along with the
  `LatexWrapper` struct that its `to_latex` method returns. The output is a fragment rather than a
  complete expression, carrying no `$`, `\(`, `\[`, or environment of its own and leaving those
  to the caller, so that one fragment can be embedded in another. `fmt_latex`, the method
  implementors define, takes a `Formatter` rather than returning a `String`, so that a value
  built out of smaller values writes its parts into a single buffer instead of allocating once per
  level of nesting. So far it is implemented for the primitive integers, where the fragment is
  identical to the `Display` output, and for the primitive floats, where the infinities become
  `\infty` and `-\infty`, `NaN` becomes `\text{NaN}`, the zeros keep their signs as `0.0` and
  `-0.0`, and a finite value starts from its shortest round-tripping `NiceFloat` representation,
  with an exponent rewritten in the form `1.0 \times 10^{-45}`. It is also implemented for the
  unit type, which becomes `()`; for `bool`, which becomes `\text{T}` or `\text{F}`; for
  `Ordering`, which becomes the relation symbol it stands for, `<`, `=`, or `>`; and for
  `RoundingMode`, which becomes its name in uppercase, such as `\text{FLOOR}` — there being no
  conventional mathematical symbol for a rounding mode.
- `ToLatex` for `char`, `&str`, and `String`. A fragment depicts the string rather than translating
  it, and adds no quotation marks: ordinary characters are gathered into `\text{...}` groups and
  typeset as themselves, with LaTeX's special characters escaped, while a character that LaTeX
  spells with a math-mode macro is written as that macro outside any group, so that `"100% α"`
  becomes `\text{100\% }\alpha`. Runs of spaces are preserved rather than collapsed, text-mode
  ligatures are broken so that `"--flag"` does not acquire an en dash, and control words are braced
  so that `"\n"` cannot become the undefined `\textbackslashn`. A run of superscript or subscript
  characters becomes a single script, so that `"2¹⁰"` is two raised to the tenth rather than two
  raised to the first and then to the zeroth, and `"H₂O"` becomes `\text{H}_2\text{O}`; a run of one
  kind does not run into the next, since the two would stack rather than sit side by side. The three
  superscript digits that Unicode puts in Latin-1 Supplement (`¹²³`) are respelled in math mode to
  match the other seven, which pylatexenc spells in text mode, so that a run of them is unbroken. A
  character with no LaTeX spelling is written literally, which needs an engine and a font that can
  render it. The 1553-entry character table is adapted from
  [pylatexenc](https://github.com/phfaist/pylatexenc) (MIT, © 2015-2023 Philippe Faist), which in
  turn adapted it from latexcodec (MIT, © 2011-2014 Matthias C. M. Troffaes); both notices are
  reproduced in the generated table.
- A new `ToTypst` trait, for converting a value to a Typst math-mode fragment, along with the
  `TypstWrapper` struct that its `to_typst` method returns. It mirrors `ToLatex`, with an
  implementation for every type that has one: the primitive integers and floats, `()`, `bool`,
  `Ordering`, `RoundingMode`, `char`, `&str`, `String`, and `Option<T>` whenever `T: ToTypst`. Typst
  reads Unicode natively and a quoted string typesets its contents as text, so a string needs no
  character table at all: it is one string literal, with only `\` and `"` escaped and control
  characters spelled rather than written, and `"100% α"` comes out as itself. A run of superscript
  or subscript characters is the exception, and becomes a real script, since a text font often lacks
  the Superscripts and Subscripts block. Where LaTeX writes `\text{NaN}`, `\infty`, `\bot`, and
  `\left[5\right]`, Typst writes `"NaN"`, `infinity`, `bot`, and `[5]`, the last of which Typst
  grows to fit its contents without being asked. Every fragment the tests produce is compiled by
  Typst itself, so a fragment Typst would reject cannot pass.
- `ToLatex::to_latex_string` and `ToTypst::to_typst_string`, which give the fragment as a `String`
  in one call rather than as a wrapper to be turned into one. A new `use_to_string_variant` lint
  prefers them, and the rest of the `to_*_string` family, over the long ways of saying the same
  thing: a `to_latex` or `to_typst` wrapper immediately turned into a `String`, and a `format!`
  whose whole format string is a single `{:?}`, `{:b}`, `{:o}`, `{:x}`, or `{:X}`. A method's own
  definition is left alone, since `to_binary_string` is written with `format!("{self:b}")` and
  cannot be asked to call itself.
- `ToLatex` and `ToTypst` for `Never` and for `NiceFloat<T>`. A `Never` cannot be instantiated, so
  its implementations can never be called; they exist so that a type parameter bounded by either
  trait may be `Never`, which is what lets `Option<Never>` have a fragment. A `NiceFloat`'s fragment
  is the wrapped float's own, since the float implementations already build their output from the
  `NiceFloat` representation.
- `ToLatex` and `ToTypst` for slices and for `Vec<T>`, whenever the element type has them. The
  elements' fragments are separated by commas and wrapped in square brackets, as `Option`'s are, so
  that a sequence's fragment is built out of its elements' own: `vec![1u8, 2, 3]` becomes `\left[1,
  2, 3\right]` and `[1, 2, 3]`. The brackets are not decoration; without them `[1, 2]` and `[[1],
  [2]]` would share a fragment. LaTeX's grow with `\left` and `\right`, and Typst's grow on their
  own.
- `ToLatex` and `ToTypst` for `HashSet<T>` and `BTreeSet<T>`, whenever the element type has them.
  These are as the slice implementations are, but wrapped in braces, as a set is written in
  mathematics: `BTreeSet::from([3u8, 1, 2])` becomes `\left\{1, 2, 3\right\}` and `{1, 2, 3}`. A
  `HashSet`'s elements are sorted first, which is why its implementations ask for `Ord` where a
  `HashSet` does not: a `HashSet` iterates in an order that depends on its hasher, so without
  sorting two equal sets could have different fragments, and the same set could have a different
  fragment in the next run. Sorting also makes a `HashSet`'s fragment agree with the `BTreeSet` of
  the same elements.
- `ToLatex` and `ToTypst` for `HashMap<K, V>` and `BTreeMap<K, V>`, whenever the key and value types
  have them. Each entry is written as its key, a "maps to" arrow, and its value; the entries are
  separated by commas and wrapped in braces, as a map is a set of associations:
  `BTreeMap::from([(1u8, 10u8), (2, 20)])` becomes `\left\{1 \mapsto 10, 2 \mapsto 20\right\}` and
  `{1 |-> 10, 2 |-> 20}`. Two-line matrix notation was considered and rejected, since it means a
  permutation specifically. As for `HashSet`, a `HashMap`'s entries are sorted by key first, so its
  implementations ask for `Ord` where a `HashMap` does not.
- `ToLatex` and `ToTypst` for tuples of one to eight elements, whenever every element type has them.
  The elements' fragments are separated by commas and wrapped in parentheses, so `(1u8, 2u8)`
  becomes `\left(1, 2\right)` and `(1, 2)`; the elements need not share a type, and a tuple may hold
  another. Rust has no way to write one implementation for every arity, so these stop at eight, as
  the rest of this crate's tuple machinery does. Since the orphan rule keeps another crate from
  implementing either trait for a longer tuple, the new `latex_tuple!` and `typst_tuple!` macros
  write those fragments instead, as do the `latex_tuple` and `typst_tuple` functions they call,
  which take their elements as trait objects. That works because `fmt_latex` and `fmt_typst` are
  object-safe.
- `ToLatex` and `ToTypst` for `FoerSequence<T>`, whenever the element type has them. The elements
  are bracketed and comma-separated as a sequence's are, and the repeating part, if there is one,
  goes under a vinculum: `[1, 2, [3, 4]]` becomes `\left[1, 2, \overline{3, 4}\right]` and `[1, 2,
  overline(3 comma 4)]`. Inside the Typst vinculum the elements are separated by Typst's `comma`
  symbol rather than by a literal comma, since `overline` takes a single body and a literal comma
  there would be read as an argument separator.
- `ToLatex` and `ToTypst` for the union types, whenever every variant's type has them. The fragment
  is the variant's letter, upright, followed by the wrapped value's own fragment in parentheses, so
  `Union2::A(2)` becomes `\text{A}\left(2\right)` and `"A"(2)`; the letter is what keeps two
  variants holding equal values apart. The implementations are written by `union_struct!`, so a
  `Union3` or longer union defined outside this crate gets them too. They use fully qualified paths,
  so the macro asks its callers for no new imports.
- `ToLatex` and `ToTypst` for `&T` whenever `T` has them, so a reference is invisible: it writes
  what its referent would, which is what lets a collection of references be written at all. `&str`
  and slices keep implementations of their own rather than reaching the blanket one, since their
  referents are unsized; they write the same fragments either way.
- `ToLatex` and `ToTypst` for arrays `[T; N]`, which write what the slice of them would. Before this
  an array had no implementation at all: the `to_latex` and `to_typst` methods require `Self:
  Sized`, so an array could not reach the slice implementation by coercion.
- `ToLatex` and `ToTypst` for `Factors`, writing a prime factorization as a product of prime powers:
  the factorization of 90 becomes `2 \times 3^2 \times 5` and `2 times 3^2 times 5`. An exponent of
  1 is left off, as it is when a factorization is written by hand, and the factorization of 1, which
  has no prime factors, becomes `1`: the empty product, which is what it multiplies out to.
- `ToLatex` and `ToTypst` for `Natural`, `Integer`, `GaussianInteger`, and the
  `ComparableGaussianInteger` and `ComparableGaussianIntegerRef` wrappers. Each fragment is what
  `Display` gives, which is already what math mode wants: decimal digits for a `Natural`, those with
  a leading minus for an `Integer`, and for a `GaussianInteger` the usual `2-3i`, with coefficients
  of 1 and -1 elided and a purely real or imaginary value written as one term. The imaginary unit is
  a plain `i`, set in italics as most mathematical writing sets it. The wrappers write what the
  value they wrap does, since they exist to give an ordering.
- `ToLatex` and `ToTypst` for `Rational`, `GaussianRational`, and the `ComparableGaussianRational`
  and `ComparableGaussianRationalRef` wrappers. A value whose denominator is 1 is written as its
  numerator alone, and otherwise as a fraction: `\frac{22}{7}` and `frac(22, 7)`. A sign is written
  outside the fraction, as `-\frac{2}{3}` rather than `\frac{-2}{3}`, since it belongs to the value
  and not to its numerator. An imaginary term puts the imaginary unit in the numerator, so 5/6 times
  i is `\frac{5i}{6}` rather than a fraction with an `i` hung off it, matching how `Display` writes
  `5i/6`; coefficients of 1 are elided, giving `\frac{i}{2}`.
- `ToLatex` and `ToTypst` for `Float` and the `ComparableFloat` and `ComparableFloatRef` wrappers,
  written as the primitive floats are. A NaN becomes `\text{NaN}` and the infinities become `\infty`
  and `-\infty`; a finite `Float` is written as `Display` writes it, with the exponent, if there is
  one, lifted into a real power of ten, so `1.3e30` becomes `1.3 \times 10^{30}`. As with `Display`,
  the digit count follows the `Float`'s precision rather than its value, and the two zeros are kept
  apart.
- A new `vars` module, holding schemes for naming variables. A polynomial's variables are numbered
  rather than named, so something has to turn those numbers into names and names back into numbers;
  the new `VarScheme` trait is that something, and it lets one polynomial be shown as $x_0 + x_1$,
  or as $x + y$, or with whatever names a caller has in mind, while the polynomial itself knows
  nothing about any of them. A scheme names a variable in three languages — as plain text, as
  LaTeX, and as Typst — of which only the plain name is read back, by `parse_var`. `VarScheme::var`
  gives a `Var` handle, a scheme together with an index, which implements `Display`, `ToLatex`, and
  `ToTypst`, so that a variable can be written wherever any of those is expected; `Var::new` does
  the same for a scheme behind a `dyn`, which the trait supports, so a scheme may be chosen at run
  time. The trait's contract is that a name is never empty, holds no reserved character, belongs to
  one variable alone, and reads back as that variable; the new `char_is_reserved` says which
  characters are reserved, namely the digits, `+`, `-`, `*`, `/`, `^`, `(`, `)`, `,`, and
  whitespace. Keeping those out of the names is what lets a polynomial be written without
  separators and still be read back, since a name is then exactly a longest run of unreserved
  characters. The design follows the `Var` and `ParsableVar` classes of Azurite, a separate project
  of the author's, where the same four conditions are theorems rather than a contract; the `n` that
  bounds a variable type there becomes the scheme's `capacity`, which a scheme with no bound
  reports as `None`.
- Nine naming schemes, one per module under `vars`: `IndexedVars` and `IndexedCapsVars`, which name
  variables `x₀, x₁, x₂, …` and `X₀, X₁, X₂, …`, writing the index as a run of Unicode subscript
  digits and, in LaTeX and Typst, as a real subscript, braced or parenthesized only when it is more
  than one digit long; `AbcVars` and `AbcCapsVars`, the 26 letters in their usual order; `XyzVars`
  and `XyzCapsVars`, the same 26 letters ordered as a mathematician reaches for them, `x, y, z, w,
  v, …, a`; `GreekVars` and `GreekCapsVars`, the 24 Greek letters, skipping the final sigma, which
  is a second form of a letter already named, and the one code point Unicode leaves unassigned
  among the capitals; and `ListVars`, which takes its names from the caller and checks them once,
  when it is made, so that the scheme itself cannot fail. Only `IndexedVars` and `IndexedCapsVars`
  have no capacity, since an index is written out rather than looked up. In LaTeX a Greek letter is
  written with its macro where it has one and as the Latin letter it looks like where it does not,
  since LaTeX has no `\omicron` or `\Alpha`; the spelling is read off the same character table that
  `ToLatex for char` consults, rather than written out a second time. In Typst a Greek letter is
  written as itself, which Typst reads natively. A name that is a single ASCII letter is written
  bare in both languages, so that both set it in math italics as a variable should be, and a longer
  name is set upright; that is what the trait's two markup methods do by default, which is why
  `ListVars` needs only three methods and a scheme written outside this crate needs only the same
  three.
- `chars::scripts`, with `fmt_subscript_digits` and `parse_subscript_digits`, which write and read a
  number as a run of Unicode subscript digits. The two are inverse: parsing accepts exactly what
  writing produces and nothing else, rejecting the empty string, ASCII digits, a leading zero, and a
  number too large for a `u64`, so that a number has one spelling rather than several. `IndexedVars`
  is built on them.
- `ToLatex` for `Option<T>` whenever `T: ToLatex`. `None` becomes `\bot`, and `Some` wraps its
  value in square brackets written with `\left` and `\right`, so that they grow to fit a value
  taller than one line: `Some(5)` becomes `\left[5\right]`. The brackets are not decoration:
  without them `Some(None)` and `None` would share a fragment, and distinct values would be
  indistinguishable. Braces would have served as well, but this crate's documentation already
  spells the Iverson bracket with them.
- Exhaustive generators of ordered [`Vec`]s, the fourth quadrant alongside all `Vec`s, unique
  `Vec`s, and ordered unique `Vec`s: the elements of each `Vec` appear in the order of the source
  iterator but may repeat, so the `Vec`s are the multisets of the elements, each written in source
  order. `exhaustive_ordered_vecs_fixed_length` generates those of one length by pairing each
  ordered unique `Vec` with the compositions that assign its elements multiplicities, which is how
  `exhaustive_unique_vecs` is built from ordered unique `Vec`s and permutations, and
  `exhaustive_ordered_vecs_from_length_iterator` runs that for each length an iterator produces, the
  way `exhaustive_vecs_from_length_iterator` does; `exhaustive_ordered_vecs`, with `_min_length`,
  `_length_range`, and `_length_inclusive_range` variants, are built on it, so that the lengths of
  their output grow logarithmically, as the all-`Vec`s family's do. (Interleaving subsets rather
  than lengths, whatever the index sequence, gives one subset a constant share of the output and
  makes lengths grow linearly instead.) `shortlex_ordered_vecs` and its `_min_length`,
  `_length_range`, and `_length_inclusive_range` variants generate them in order of increasing
  length and lexicographically within each length; and `lex_ordered_vecs_fixed_length`,
  `_length_range`, and `_length_inclusive_range` generate them lexicographically. There is no
  unbounded lexicographic variant, since with repetition allowed it would produce `[x]`, `[x, x]`,
  `[x, x, x]`, and so on forever without reaching a second element — the same reason the all-`Vec`s
  family has `shortlex_vecs` but no `lex_vecs`. The count for a fixed length $k$ from $n$ elements
  is $\binom{n+k-1}{k}$, and over a nonempty source the unbounded generators are infinite.

- Random generators of ordered [`Vec`]s, matching the new exhaustive ones: `random_ordered_vecs`,
  with `_fixed_length`, `_from_length_iterator`, `_min_length`, `_length_range`, and
  `_length_inclusive_range` variants. As for random ordered unique [`Vec`]s, "ordered" here means
  sorted by [`Ord`] rather than by a source iterator's order, so each generator draws a random
  [`Vec`] and sorts it. Unlike the unique versions, these place no demand on the element iterator:
  since elements may repeat, the requested length is always reachable, and no iteration can hang
  waiting for distinct values.

- Exhaustive generators of [`HashMap`]s and [`BTreeMap`]s, in a new `maps` module. Each map is a set
  of keys paired with an assignment of values to them, so they are generated by pairing the ordered
  unique key [`Vec`]s with the length-matched value [`Vec`]s. Besides the plain generators there are
  `_fixed_size`, `_min_size`, `_size_range`, and `_size_inclusive_range` variants restricting the
  number of keys; `_fixed_unique_value_count`, `_unique_value_count_range`, and
  `_unique_value_count_inclusive_range` variants restricting the number of distinct values; and
  `_size_and_unique_value_count_inclusive_range`, which restricts both. A map with $k$ entries has
  between 1 and $k$ distinct values, or 0 if $k$ is 0, so the two restrictions are intersected with
  that range rather than applied independently.
- Random generators of [`HashMap`]s and [`BTreeMap`]s, matching the new exhaustive ones:
  `random_hash_maps` and `random_b_tree_maps`, with `_fixed_size`, `_from_size_iterator`,
  `_min_size`, `_size_range`, and `_size_inclusive_range` variants, plus
  `_fixed_unique_value_count`, `_unique_value_count_range`, `_unique_value_count_inclusive_range`,
  and `_size_and_unique_value_count_inclusive_range`, which restrict the number of distinct values
  as the exhaustive generators do. Sizes come from a geometric distribution, as lengths do
  elsewhere, except where a size range is given and they are uniform. A map with $k$ entries has
  between 1 and $k$ distinct values, or 0 if $k$ is 0, so the size is drawn first and the
  distinct-value count is then drawn uniformly from those the size admits; when both are restricted,
  the sizes are drawn only from those that admit an allowed count. Maps with the same size and
  distinct-value count are not equally likely — those whose values are spread evenly over the keys
  are favored — but every such map is reachable. Each entry consumes exactly one draw from the value
  iterator, and a repeated key costs a key draw but no value draw; pairing keys with values by the
  map's own iteration order instead would make a [`HashMap`]'s contents depend on the hasher, and so
  differ between runs. As for random sets, the key iterator must be able to produce as many distinct
  keys as the largest size requested — and, for the unique-value-count generators, the value
  iterator as many distinct values as the largest count requested — or the generator will hang.

- `exhaustive_vecs_fixed_length_with_distinct_count_inclusive_range`, generating the [`Vec`]s of a
  fixed length whose number of distinct elements lies in a range. Filtering unrestricted [`Vec`]s
  would not do: asking for one distinct element among length-$k$ [`Vec`]s over $n$ elements passes
  roughly one in $n^{k-1}$. Instead each [`Vec`] is built from a restricted growth string, which
  says which positions share an element, and a [`Vec`] of distinct elements, which says what the
  string's symbols stand for in order of first appearance; every such [`Vec`] arises from exactly
  one such pair.
- `restricted_growth_strings`, generating the [`Vec`]s $(a_0, \ldots, a_{k-1})$ with $a_0 = 0$ and
  $a_i \leq 1 + \max(a_0, \ldots, a_{i-1})$ that use a given number of distinct symbols. These
  correspond to the partitions of $k$ labeled objects into a given number of nonempty blocks, so the
  output length is a Stirling number of the second kind.
- `exhaustive_vecs_with_last` and its `_min_length`, `_length_range`, and
  `_length_inclusive_range` variants, along with `exhaustive_vecs_with_last_fixed_length` and
  `exhaustive_vecs_with_last_from_length_iterator`: a family that builds each [`Vec`] from two
  iterators, one supplying every element but the last and the other supplying the last. It exists
  for the sequences whose final element is special — the coefficients of a polynomial, whose
  leading coefficient may not be zero, are the motivating case. Generating all [`Vec`]s and
  filtering is far too slow, since the fraction that survives shrinks with the length; pairing a
  [`Vec`] of the earlier elements with a last element is unbalanced, since the pair generator
  cannot see that one half is a [`Vec`] and grows it far more slowly than the other. These
  generators instead reuse the length-two tuple machinery that `exhaustive_vecs_fixed_length`
  already uses, with an output-type map that sends every slot but the last to the first iterator
  and the last slot to the second, so that a last element is exactly as expensive as any other and
  the bit-distribution logic is shared rather than reimplemented. The lengths are stepped by a
  `bit_distributor_sequence` rather than a `ruler_sequence`: with the ruler sequence half of the
  output has length one, which for polynomials means half of them are constants.
- `random_vecs_with_last` and its `_min_length`, `_length_range`, and `_length_inclusive_range`
  variants, along with `random_vecs_with_last_fixed_length` and
  `random_vecs_with_last_from_length_iterator`, the random counterparts of the above. The lengths
  come from a geometric distribution, as they do for `random_vecs`, except where a length range is
  given and they are uniform.
- A new `UnsignedPolynomial<T>` type, a univariate polynomial whose coefficients are unsigned
  primitive integers, held as a
  [`Vec`] in ascending order of degree with no trailing zero — so the zero polynomial has no
  coefficients at all, and `Eq`, `Hash`, and `Debug` can be derived. It is the small-coefficient
  member of the polynomial family, meant for polynomials modulo a small modulus, and it mirrors
  `NaturalPolynomial` in malachite-nz. `from_coefficients_asc` normalizes a [`Vec`] by trimming
  trailing zeros; `coefficients_asc` lends the coefficients back and `into_coefficients_asc`
  hands them over; `degree` returns an `Option<u64>`, `None` for the zero polynomial, since zero
  has no degree rather than a degree of zero; `coefficient` reads a coefficient at any index,
  giving zero past the degree however far past, and `leading_coefficient` reads the last one,
  giving zero for the zero polynomial. Unlike its bignum counterparts, which lend a reference,
  both return a [`u64`] by value. `mutate_coefficient` allows a coefficient to be changed in
  place, growing the polynomial with zeros if the index is past the degree and trimming it
  afterwards, the way `Rational::mutate_numerator` does. `Zero` is implemented, with a `const`
  `ZERO`, and `one` and `two` are provided as functions rather than constants, since a nonzero
  constant polynomial owns a heap allocation. `From` is implemented for everything a [`u64`] can
  be converted from.
- `Display` and `FromStr` for `UnsignedPolynomial`, along with `to_string_with` and `from_string_with`,
  which name the variable with any `VarScheme` rather than the default `x`. The format is the one
  Azurite uses: terms in decreasing degree joined with `+`, an exponent of one elided, a
  coefficient of one elided, and `*` between a coefficient and its variable, so that `x^2+3*x+2`
  reads back as itself. The zero polynomial is `0`. `FromStr` accepts the terms in any order and
  tolerates a leading zero or an explicit `^1`, but rejects anything `Display` would never write,
  such as a zero coefficient in a term, two terms of the same degree, or a space.
- `ToLatex` and `ToTypst` for `UnsignedPolynomial`, with `to_latex_string_with` and
  `to_typst_string_with` for a named variable. Neither language writes the `*`, and LaTeX braces
  an exponent of more than one digit while Typst parenthesizes it.
- A new `Polynomial` trait, in `malachite_base::polynomial`, holding what every polynomial type has
  in common: `one`, `two`, `x`, `from_coefficients_asc`, `into_coefficients_asc`, `degree`, `len`,
  `coefficient`, `leading_coefficient`, `mutate_coefficient`, `zero_coefficients`, `reverse`,
  `reverse_assign`, `truncate`, `truncate_assign`, `to_string_with`, `to_latex_string_with`,
  `to_typst_string_with`, and `from_string_with`. `len` is the number of coefficients a polynomial
  holds, like FLINT's `fmpz_poly_length`: one more than the degree, and 0 for the zero polynomial.
  `zero_coefficients(start, end)` sets the coefficients of $x^i$ for $i$ in `start..end` to zero,
  like `fmpz_poly_zero_coeffs`, lowering the degree when the range reaches the leading coefficient;
  a `RationalPolynomial` is reduced to lowest terms again afterwards. `reverse(len)` and
  `reverse_assign(len)` truncate or zero-pad a polynomial to `len` coefficients and reverse them,
  like `fmpz_poly_reverse`, so that the result is $x^{len-1} (p \bmod x^{len})(1/x)$.
  `truncate(len)` and `truncate_assign(len)` keep the first `len` coefficients, giving $p \bmod
  x^{len}$, like `fmpz_poly_set_trunc` and `fmpz_poly_truncate` respectively; `truncate` returns a
  new polynomial rather than shortening in place as `Vec::truncate` does. The trait is implemented
  for `UnsignedPolynomial`, `NaturalPolynomial`, `IntegerPolynomial`, and `RationalPolynomial`, and
  those functions are its methods rather than inherent ones, so code that calls them needs `use
  malachite_base::polynomial::Polynomial;`. A coefficient is returned as a `CoefficientOutput`,
  which is a reference where a polynomial holds its coefficients as bignums and a value where a
  coefficient is a primitive or has to be built, as a `RationalPolynomial`'s is.
- A new `EqTruncated` trait, in `malachite_base::polynomial`, with `eq_truncated(&self, other,
  len)`, which determines whether two polynomials agree below $x^{len}$, like FLINT's
  `fmpz_poly_equal_trunc`, without building either truncation. It is implemented for each of
  `UnsignedPolynomial`, `NaturalPolynomial`, `IntegerPolynomial`, and `RationalPolynomial` against
  itself and, in both orders, against each of the others.
- New `MulPowerOfX` and `MulPowerOfXAssign` traits, in `malachite_base::polynomial`, which multiply
  a polynomial by $x^n$, moving every coefficient up by $n$ places, like FLINT's
  `fmpz_poly_shift_left`, `fmpq_poly_shift_left`, `fmpz_mod_poly_shift_left`, and
  `nmod_poly_shift_left`. They are implemented for all four polynomial types, taking the polynomial
  by value or by reference. The name avoids "shift", since `<<` throughout Malachite scales by a
  power of 2.
- New `DivPowerOfX` and `DivPowerOfXAssign` traits, in `malachite_base::polynomial`, which divide a
  polynomial by $x^n$ and discard the remainder, dropping the lowest $n$ coefficients, like FLINT's
  `fmpz_poly_shift_right`, `fmpq_poly_shift_right`, `fmpz_mod_poly_shift_right`, and
  `nmod_poly_shift_right`. They are implemented for all four polynomial types, taking the
  polynomial by value or by reference. A `RationalPolynomial` result is reduced to lowest terms,
  since the dropped coefficients can be the ones that kept the numerator coprime to the
  denominator.
- New `ComposePowerOfX` and `ComposePowerOfXAssign` traits, in `malachite_base::polynomial`, which
  replace a polynomial $p$ with $p(x^k)$, moving the coefficient of $x^i$ to $x^{ik}$, like FLINT's
  `fmpz_poly_inflate`, `fmpz_mod_poly_inflate`, and `nmod_poly_inflate`. They are implemented for
  all four polynomial types, taking the polynomial by value or by reference. With $k = 0$ the result
  is the constant $p(1)$; for `UnsignedPolynomial<T>` this panics if the sum of the coefficients
  overflows `T`, and it is never reduced modulo anything.
- A new `ExponentGcd` trait, in `malachite_base::polynomial`, whose `exponent_gcd` gives the
  greatest common divisor of the exponents at which a polynomial has nonzero coefficients: the
  largest $k$ such that $p(x) = q(x^k)$, when $p$ is not constant. It is like FLINT's
  `fmpz_poly_deflation`, `fmpz_mod_poly_deflation`, and `nmod_poly_deflation`, except that a
  nonzero constant gives 0 rather than 1, so the result is 0 exactly for the constants. It is
  implemented for all four polynomial types.
- New `DeflatePowerOfX` and `DeflatePowerOfXAssign` traits, in `malachite_base::polynomial`, which
  replace a polynomial $p$ with the $q$ such that $q(x^n) = p(x)$, the inverse of
  `ComposePowerOfX`, like FLINT's `fmpz_poly_deflate`, `fmpz_mod_poly_deflate`, and
  `nmod_poly_deflate`. Where FLINT silently drops the coefficients at exponents that are not
  multiples of $n$, these panic, as they do when $n$ is 0. They are implemented for all four
  polynomial types, taking the polynomial by value or by reference.
- `Shl` and `ShlAssign` for `NaturalPolynomial` and `IntegerPolynomial`, with every unsigned
  primitive integer shift amount, taking the polynomial by value or by reference. Every coefficient
  is shifted, multiplying the polynomial by a power of 2, like FLINT's `fmpz_poly_scalar_mul_2exp`.
- `Shl`, `ShlAssign`, `Shr`, and `ShrAssign` for `RationalPolynomial`, with every unsigned and
  signed primitive integer shift amount, taking the polynomial by value or by reference. `Shl`
  multiplies by a power of 2 and `Shr` divides by one, and a negative shift does the opposite.
  Factors of 2 are cancelled against the denominator, or against the numerator's coefficients,
  before the rest of the shift is applied, so the result stays in lowest terms. `RationalPolynomial`
  is the only polynomial type with `Shr`.
- `ModPowerOf2Shl` and `ModPowerOf2ShlAssign` for `NaturalPolynomial` and `UnsignedPolynomial`,
  with every unsigned primitive integer shift amount, taking the polynomial by value or by
  reference. Every coefficient is shifted and reduced modulo $2^k$; the coefficients must already
  be reduced.
- `ModShl` and `ModShlAssign` for `NaturalPolynomial`, with every unsigned primitive integer shift
  amount, taking the polynomial and the `Natural` modulus by value or by reference, and for
  `UnsignedPolynomial<T>`, with every unsigned primitive integer shift amount and a `T` modulus.
  $2^k \bmod m$ is computed once and every coefficient is multiplied by it; the coefficients must
  already be reduced.
- New `Derivative`, `DerivativeAssign`, `ModDerivative`, `ModDerivativeAssign`,
  `ModPowerOf2Derivative`, and `ModPowerOf2DerivativeAssign` traits, in
  `malachite_base::polynomial`. `Derivative` is implemented for `IntegerPolynomial`,
  `NaturalPolynomial`, and `RationalPolynomial`, like FLINT's `fmpz_poly_derivative` and
  `fmpq_poly_derivative`; the rational derivative is brought back to lowest terms. `ModDerivative`
  and `ModPowerOf2Derivative` are implemented for `NaturalPolynomial` and `UnsignedPolynomial`, like
  FLINT's `fmpz_mod_poly_derivative` and `nmod_poly_derivative`; the coefficients must already be
  reduced, and the result is trimmed, since the derivative can lose any number of degrees.
- New `NthDerivative`, `NthDerivativeAssign`, `ModNthDerivative`, `ModNthDerivativeAssign`,
  `ModPowerOf2NthDerivative`, and `ModPowerOf2NthDerivativeAssign` traits, in
  `malachite_base::polynomial`, implemented for the same types as the corresponding derivative
  traits. `NthDerivative` is like FLINT's `fmpz_poly_nth_derivative` and `fmpq_poly_nth_derivative`.
  FLINT has no modular $n$th derivative; the modular versions multiply each coefficient by its
  falling factorial modulo $m$ or $2^k$, and return zero at once when the modulus divides $n!$.
- New `BitPack` and `BitUnpack` traits, in `malachite_base::polynomial`, implemented for
  `IntegerPolynomial` and `NaturalPolynomial`. `bit_pack` places the coefficient of $x^i$ at bit
  $ib$ of an `Integer` or `Natural`: the value $p(2^b)$. It is like FLINT's `fmpz_poly_bit_pack`
  when every coefficient fits in its field, except that it returns $p(1)$ rather than 0 for $b = 0$
  and lets wider coefficients overlap rather than truncating them. `bit_unpack` is the inverse,
  like FLINT's `fmpz_poly_bit_unpack` (signed fields, for `IntegerPolynomial`) and
  `fmpz_poly_bit_unpack_unsigned` (for `NaturalPolynomial`), except that it panics when $b = 0$.
- Multiplication of `IntegerPolynomial`s: `Mul` and `MulAssign`, like FLINT's `fmpz_poly_mul`;
  `Square` and `SquareAssign`, like `fmpz_poly_sqr`; and the new `MulTruncated`,
  `MulTruncatedAssign`, `SquareTruncated`, and `SquareTruncatedAssign` traits, in
  `malachite_base::polynomial`, which keep only the coefficients of $x^i$ for $i$ below a given
  length, like `fmpz_poly_mullow` and `fmpz_poly_sqrlow`. They use schoolbook multiplication,
  word-sized arithmetic when the coefficients and the product are small enough (FLINT's `tiny`
  kernels), Karatsuba multiplication for short polynomials with large coefficients, Kronecker
  substitution, which packs each polynomial into a single `Natural` and multiplies those, and, for
  long polynomials whose product's coefficients fit, a number-theoretic transform modulo up to eight
  word-sized primes (the polynomial counterpart of the small-prime FFT that `Natural` multiplication
  already uses), and Schönhage–Strassen multiplication, a truncated transform over residues modulo
  $2^N + 1$ that needs no multiplications, for coefficients of hundreds to thousands of bits,
  choosing among them as FLINT does, except that Schönhage–Strassen is used over a wider, measured
  range of lengths. When either factor is a constant, the forms that take the other
  by value multiply its coefficients in place.
- The same multiplication, squaring, and truncated multiplication and squaring for
  `NaturalPolynomial`s: `Mul`, `MulAssign`, `Square`, `SquareAssign`, `MulTruncated`,
  `MulTruncatedAssign`, `SquareTruncated`, and `SquareTruncatedAssign`, taking each operand by
  value or by reference. The algorithms and the choice among them are shared with
  `IntegerPolynomial`, through code that is generic over the coefficient type, so with natural
  coefficients they take the paths for non-negative coefficients.
- Multiplication, squaring, and truncated multiplication and squaring of `NaturalPolynomial`s
  modulo $2^k$: `ModPowerOf2Mul`, `ModPowerOf2MulAssign`, `ModPowerOf2Square`, and
  `ModPowerOf2SquareAssign`, and the new `ModPowerOf2MulTruncated`,
  `ModPowerOf2MulTruncatedAssign`, `ModPowerOf2SquareTruncated`, and
  `ModPowerOf2SquareTruncatedAssign` traits, in `malachite_base::polynomial`, like FLINT's
  `fmpz_mod_poly_mul`, `fmpz_mod_poly_sqr`, and `fmpz_mod_poly_mullow` with the modulus $2^k$.
  Every coefficient of the inputs must already be reduced modulo $2^k$. For short polynomials,
  where it measured faster, the coefficient products are computed modulo $2^k$ too, with low-half
  multiplication, by schoolbook or Karatsuba multiplication; for $k$ no greater than the word
  width this is word arithmetic, through kernels in malachite-base that will also serve
  `UnsignedPolynomial`. With 32- to 64-bit coefficients this is several times faster than the
  full product.
- `Pow` and `PowAssign` for `IntegerPolynomial`, `NaturalPolynomial`, and `RationalPolynomial`, with
  a `u64` exponent, like FLINT's `fmpz_poly_pow` and `fmpq_poly_pow`. The power is computed by the
  binomial theorem, J. C. P. Miller's multinomial recurrence, an addition chain, or binary
  exponentiation, chosen by criteria measured for Malachite's multiplication, after removing any
  factor of $x^k$. New `PowTruncated` and `PowTruncatedAssign` traits, in
  `malachite_base::polynomial`, implemented for all three like FLINT's `fmpz_poly_pow_trunc` and
  `fmpq_poly_pow_trunc`, raise a polynomial to a power modulo $x^n$.
- `ModPow` and `ModPowAssign` for `NaturalPolynomial` with a `Natural` modulus and for
  `UnsignedPolynomial<T>` with a `T` modulus, like FLINT's `fmpz_mod_poly_pow` and `nmod_poly_pow`,
  and new `ModPowTruncated` and `ModPowTruncatedAssign` traits, in `malachite_base::polynomial`,
  implemented for both types like `fmpz_mod_poly_pow_trunc` and `nmod_poly_pow_trunc`. The
  coefficients must already be reduced modulo $m$. As with the power-of-2 versions, the power is
  computed by binary exponentiation with each step trimmed, or, for `NaturalPolynomial`, as by `Pow`
  when no coefficient of the power over the integers can reach $m$.
- `ModPowerOf2Pow` and `ModPowerOf2PowAssign` for `NaturalPolynomial` and `UnsignedPolynomial<T>`,
  like FLINT's `fmpz_mod_poly_pow` and `nmod_poly_pow` with the modulus $2^k$, and new
  `ModPowerOf2PowTruncated` and `ModPowerOf2PowTruncatedAssign` traits, in
  `malachite_base::polynomial`, implemented for both types like `fmpz_mod_poly_pow_trunc` and
  `nmod_poly_pow_trunc`. The coefficients must already be reduced modulo $2^k$. The power is
  computed by binary exponentiation, trimming after each step since leading coefficients can vanish
  modulo $2^k$; for `NaturalPolynomial`, when no coefficient of the power over the integers can
  reach $2^k$, it is computed as by `Pow` instead.
- New `ModIntegral` and `ModIntegralAssign` traits, in `malachite_base::polynomial`, implemented for
  `UnsignedPolynomial<T>` with a `T` modulus, like FLINT's `nmod_poly_integral`, and for
  `NaturalPolynomial` with a `Natural` modulus taken by value or by reference, which FLINT lacks: the
  integral modulo `m` whose constant term is zero. An index needs to be a unit modulo `m` only where
  the coefficient it divides is nonzero, unlike in FLINT, which needs every index up to the degree
  plus 1 to be a unit (so FLINT cannot integrate $x^2$ modulo 8, but Malachite gives $3x^3$); all
  the divisions share one modular inversion.
- New `ModPowerOf2Integral` and `ModPowerOf2IntegralAssign` traits, in `malachite_base::polynomial`,
  implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`: the integral modulo $2^k$ whose
  constant term is zero, defined when every nonzero coefficient belongs to an even power of $x$.
  FLINT has no counterpart, and its `nmod_poly_integral` cannot integrate anything of degree 1 or
  more modulo $2^k$.
- New `Integral` and `IntegralAssign` traits, in `malachite_base::polynomial`, implemented for
  `RationalPolynomial`, like FLINT's `fmpq_poly_integral`: the integral whose constant term is
  zero. The result is built in lowest terms coefficient by coefficient, each divisor first
  cancelling what it shares with its coefficient, so no GCD of the whole polynomial is needed.
- Multiplication, squaring, and truncated multiplication and squaring of `RationalPolynomial`s:
  `Mul`, `MulAssign`, `Square`, `SquareAssign`, `MulTruncated`, `MulTruncatedAssign`,
  `SquareTruncated`, and `SquareTruncatedAssign`, taking each polynomial by value or by reference,
  like FLINT's `fmpq_poly_mul` and `fmpq_poly_mullow`. The numerators are multiplied as
  `IntegerPolynomial`s. A product divides the GCD of each numerator's content and the other
  denominator out of both before multiplying, as a TODO in FLINT's `_fmpq_poly_mul` suggests, so
  that the multiplication works on smaller numbers; a square needs no GCD, and a truncated product
  is reduced after truncation.
- Multiplication, squaring, and truncated multiplication and squaring of `UnsignedPolynomial<T>`s
  modulo a `T`: `ModMul`, `ModMulAssign`, `ModSquare`, `ModSquareAssign`, `ModMulTruncated`,
  `ModMulTruncatedAssign`, `ModSquareTruncated`, and `ModSquareTruncatedAssign`, taking each
  polynomial by value or by reference, like FLINT's `nmod_poly_mul` and `nmod_poly_mullow`. Every
  coefficient of the inputs must already be reduced modulo the modulus. These use the word kernels
  that `NaturalPolynomial` uses for word-sized moduli, by schoolbook or Karatsuba multiplication.
- Multiplication, squaring, and truncated multiplication and squaring of `UnsignedPolynomial<T>`s
  modulo $2^k$, for $k$ no greater than the width of `T`: `ModPowerOf2Mul`, `ModPowerOf2MulAssign`,
  `ModPowerOf2Square`, `ModPowerOf2SquareAssign`, `ModPowerOf2MulTruncated`,
  `ModPowerOf2MulTruncatedAssign`, `ModPowerOf2SquareTruncated`, and
  `ModPowerOf2SquareTruncatedAssign`, taking each polynomial by value or by reference, like FLINT's
  `nmod_poly_mul` and `nmod_poly_mullow` with the modulus $2^k$. Every coefficient of the inputs
  must already be reduced modulo $2^k$. These use the word kernels above, by schoolbook or
  Karatsuba multiplication.
- Multiplication, squaring, and truncated multiplication and squaring of `NaturalPolynomial`s
  modulo a `Natural`: `ModMul`, `ModMulAssign`, `ModSquare`, and `ModSquareAssign`, and the new
  `ModMulTruncated`, `ModMulTruncatedAssign`, `ModSquareTruncated`, and `ModSquareTruncatedAssign`
  traits, in `malachite_base::polynomial`, taking each polynomial and the modulus by value or by
  reference, like FLINT's `fmpz_mod_poly_mul`, `fmpz_mod_poly_sqr`, and `fmpz_mod_poly_mullow`.
  Every coefficient of the inputs must already be reduced modulo the modulus. When the modulus fits
  in a word and the polynomials are short enough, the product is computed by word kernels in
  malachite-base that will also serve `UnsignedPolynomial`: as in FLINT's `_nmod_poly_mul`, each
  coefficient is accumulated exactly in one, two, or three words, depending on how large it can
  get, and reduced once, by schoolbook or Karatsuba multiplication. With moduli of 33 to 64 bits
  this is two to eight times faster than the full product for short polynomials. Otherwise, as in
  FLINT's `fmpz_mod_poly` functions, the product is computed exactly and its coefficients are then
  reduced.
- New `L2NormSquared` and `FloorL2Norm` traits, in `malachite_base::polynomial`: the exact sum of
  the squares of a polynomial's coefficients, and the floor of its square root, like FLINT's
  `fmpz_poly_2norm`. Both are implemented for `&IntegerPolynomial` and `&NaturalPolynomial`, with a
  `Natural` result, and `L2NormSquared` also for `&RationalPolynomial`, with an exact `Rational`
  result.
- New `AddTruncated`, `AddTruncatedAssign`, `SubTruncated`, and `SubTruncatedAssign` traits, in
  `malachite_base::polynomial`, which add or subtract two polynomials and keep only the
  coefficients below $x^{len}$, like FLINT's `fmpz_poly_add_series` and `fmpz_poly_sub_series`.
  They are implemented for `IntegerPolynomial` and `RationalPolynomial`, like FLINT's
  `fmpq_poly_add_series` and `fmpq_poly_sub_series` for the latter, and `AddTruncated` and
  `AddTruncatedAssign` also for `NaturalPolynomial`, taking each operand by value or by reference;
  only the first `len` coefficients of each operand are read, and the result is trimmed. A
  `RationalPolynomial` result is kept in lowest terms, which after a cut can mean dividing out more
  than the GCD of the two denominators.
- New `ModPowerOf2AddTruncated`, `ModPowerOf2AddTruncatedAssign`, `ModPowerOf2SubTruncated`, and
  `ModPowerOf2SubTruncatedAssign` traits, in `malachite_base::polynomial`, which add or subtract two
  polynomials modulo $2^k$ and keep only the coefficients below $x^{len}$, taking `(other, len,
  pow)`, like FLINT's `nmod_poly_add_series` and `nmod_poly_sub_series`, and
  `fmpz_mod_poly_add_series` and `fmpz_mod_poly_sub_series`, with the modulus $2^k$. They are
  implemented for `UnsignedPolynomial<T>` and `NaturalPolynomial`, taking each operand by value or
  by reference. As for every modular operation, both operands must already be reduced, and this is
  checked for the whole of each, not only the part that is kept.
- New `ModAddTruncated`, `ModAddTruncatedAssign`, `ModSubTruncated`, and `ModSubTruncatedAssign`
  traits, in `malachite_base::polynomial`, which add or subtract two polynomials modulo $m$ and keep
  only the coefficients below $x^{len}$, taking `(other, len, m)`, like FLINT's
  `nmod_poly_add_series` and `nmod_poly_sub_series`, and `fmpz_mod_poly_add_series` and
  `fmpz_mod_poly_sub_series`. They are implemented for `UnsignedPolynomial<T>` modulo a `T` and
  `NaturalPolynomial` modulo a `Natural`, taking each polynomial, and a `Natural` modulus, by value
  or by reference. Both operands must already be reduced, and this is checked for the whole of each.
- A new `Evaluate` trait, in `malachite_base::polynomial`, whose `evaluate` substitutes a value for
  a polynomial's variable; the value's type decides the result's, through an associated `Output`
  type. It is implemented for `&IntegerPolynomial` at an `Integer` and for `&NaturalPolynomial` at a
  `Natural`, with the value taken by value or by reference, like FLINT's `fmpz_poly_evaluate_fmpz`:
  Horner's rule, or divide and conquer, which keeps the operands of each multiplication balanced,
  for polynomials that are long compared with the size of the value. Where FLINT switches at 50
  coefficients whatever the value, Malachite's crossover, tuned, depends on both: about 1024
  coefficients when the value fits in one limb, and otherwise when the length times the value's limb
  count reaches 256. `&IntegerPolynomial` also evaluates at a `Rational`, like
  `fmpz_poly_evaluate_fmpq`, giving a result in lowest terms; it works with the numerator of the
  homogenized polynomial, so that the result needs reducing only when the leading coefficient shares
  a factor with the denominator of the value. This makes it several times as fast as a direct
  translation of FLINT's algorithms, and its choice between Horner's rule and divide and conquer is
  tuned separately. `&RationalPolynomial` evaluates at a `Rational` and at an `Integer` too, like
  `fmpq_poly_evaluate_fmpq` and `fmpq_poly_evaluate_fmpz`, giving a `Rational` in lowest terms: its
  numerator's value divided by its denominator. It is not part of the `Polynomial` trait, since
  `UnsignedPolynomial` does not implement it.
- A new `ModPowerOf2Evaluate` trait, in `malachite_base::polynomial`, whose
  `mod_power_of_2_evaluate(x, pow)` evaluates a polynomial at `x` modulo $2^{pow}$. It is
  implemented for `NaturalPolynomial` at a `Natural`, taking the polynomial and the value each by
  value or by reference, and panics unless every coefficient and `x` are already reduced modulo
  $2^{pow}$. It uses Horner's rule, reducing after every step; taking the polynomial by value lets
  the coefficient that is returned outright, or that starts Horner's rule, be moved rather than
  cloned.
  It is also implemented for `UnsignedPolynomial<T>` at a `T`, for `pow` up to the width of `T`,
  with the same checks; there Horner's rule runs in wrapping arithmetic and reduces once at the end.
- A new `ModEvaluate` trait, in `malachite_base::polynomial`, whose `mod_evaluate(x, m)` evaluates a
  polynomial at `x` modulo `m`, like FLINT's `fmpz_mod_poly_evaluate_fmpz`. It is implemented for
  `NaturalPolynomial` at a `Natural` modulo a `Natural`, taking each of the three by value or by
  reference, and panics unless every coefficient and `x` are already reduced modulo `m`. It uses
  Horner's rule with the modular multiplication's precomputed data for `m` computed once.
  It is also implemented for `UnsignedPolynomial<T>` at a `T` modulo a `T`, like FLINT's
  `nmod_poly_evaluate_nmod`, with the same checks; for a long enough polynomial and a modulus whose
  top bit is clear, it multiplies by `x` with Shoup's method, lazily reduced when the modulus is at
  most a third of `T`'s range.
  It is also implemented for `&IntegerPolynomial` at a `u64` modulo a `u64`, like FLINT's
  `fmpz_poly_evaluate_mod`: the coefficients may be any `Integer`s and are reduced as the evaluation
  goes, while `x` must be reduced.
- A new `EvaluateMany` trait, in `malachite_base::polynomial`, whose `evaluate_many(xs)` evaluates a
  polynomial at each value in a slice, like FLINT's `fmpz_poly_evaluate_fmpz_vec`. It is
  implemented for `&IntegerPolynomial` at `Integer`s and `Rational`s, `&NaturalPolynomial` at
  `Natural`s, and `&RationalPolynomial` at `Rational`s and `Integer`s, every combination for which
  `Evaluate` is implemented.
- A new `ModEvaluateMany` trait, whose `mod_evaluate_many(xs, m)` evaluates a polynomial at each
  value in a slice modulo `m`, like FLINT's `nmod_poly_evaluate_nmod_vec_iter` and
  `fmpz_mod_poly_evaluate_fmpz_vec_iter`. It is implemented for `&UnsignedPolynomial<T>` at `T`s
  modulo a `T`, which evaluates a block of points in each pass over the coefficients, and for
  `&NaturalPolynomial` at `Natural`s modulo a `Natural`, taken by value or by reference, which
  checks the polynomial and precomputes the modular-multiplication data once.
- A new `ModEvaluateGeometric` trait, whose `mod_evaluate_geometric(q, k, m)` evaluates a
  polynomial at $1, q, \ldots, q^{k-1}$ modulo `m`, like FLINT's
  `nmod_poly_evaluate_geometric_nmod_vec_iter` and `nmod_poly_evaluate_geometric_nmod_vec_fast`
  with $q = r^2$. It is implemented for `&UnsignedPolynomial<T>`. Long polynomials evaluated at many
  points use Bluestein's trick, which turns the evaluation into one middle product (the coefficients
  of a product from the middle on, like FLINT's `_nmod_poly_mulmid`, computed by a Karatsuba-style
  algorithm), when `q` is a unit; it is up to 11.7 times as fast as evaluating at each power for
  64-bit moduli with the top bit set, and up to 6.9 times as fast for smaller moduli.
- New `Content`, `PrimitivePart`, `PrimitivePartAssign`, and `ContentAndPrimitivePart` traits, in
  `malachite_base::polynomial`, like FLINT's `fmpz_poly_content`, `fmpz_poly_primitive_part`,
  `fmpq_poly_content`, and `fmpq_poly_primitive_part`, with FLINT's sign convention: the content
  is non-negative and the primitive part has a non-negative leading coefficient, so that
  $p = \operatorname{sgn}(\operatorname{lc}(p)) \operatorname{cont}(p) \operatorname{pp}(p)$.
  They are implemented for all four polynomial types, taking the polynomial by value or by
  reference. The content of an `UnsignedPolynomial<T>` is a `T`; that of a `NaturalPolynomial` or
  an `IntegerPolynomial` is a `Natural`, so its sign is stated by its type; and that of a
  `RationalPolynomial` $A/d$ is the `Rational` $\operatorname{cont}(A)/d$, already in lowest terms.
  The primitive part of a `RationalPolynomial` always has denominator 1, so it is an
  `IntegerPolynomial`, and there is no `PrimitivePartAssign` for it. The GCD of the coefficients
  stops early once it reaches 1, and `content_and_primitive_part` finds the content only once.
- `is_monic` on the `Polynomial` trait, for all four polynomial types, like FLINT's
  `fmpq_poly_is_monic` and `nmod_poly_is_monic`. The zero polynomial is not monic.
- New `MakeMonic` and `MakeMonicAssign` traits, implemented for `RationalPolynomial`, like FLINT's
  `fmpq_poly_make_monic`. For $p = A/d$ the monic multiple is
  $\operatorname{pp}(A)/\operatorname{lc}(\operatorname{pp}(A))$, already in lowest terms; the zero
  polynomial is returned unchanged.
- New `ModMakeMonic` and `ModMakeMonicAssign` traits, implemented for `UnsignedPolynomial<T>` modulo
  a `T` and for `NaturalPolynomial` modulo a `Natural`, like FLINT's `nmod_poly_make_monic`,
  `fmpz_mod_poly_make_monic`, and `fmpz_mod_poly_make_monic_f` together. They return a `Result`:
  when the leading coefficient has no inverse modulo `m`, the error is its GCD with `m`, a
  nontrivial factor of `m`, where `nmod_poly_make_monic` aborts. The zero polynomial is returned
  unchanged, and the coefficients must already be reduced.
- `Gcd` and `GcdAssign` for `Integer`, with a `Natural` GCD, matching the `Natural` GCD that
  `ExtendedGcd` for `Integer` already returns. $\gcd(x, y) = \gcd(|x|, |y|)$.
- New `FallingFactorial` and `CheckedFallingFactorial` traits, computing the product
  $x(x-1)\cdots(x-n+1)$ of the $n$ consecutive numbers counting down from $x$, or 1 when $n$ is 0.
  Both are implemented for the primitive unsigned integers, where a zero factor gives an exact zero
  even when the partial products before it would overflow, and `FallingFactorial` is implemented for
  `Natural` and `Integer`. FLINT has no `fmpz` falling factorial; like its generic `gr_falling_ui`,
  this computes the rising factorial of $x - n + 1$.
- `Neg` and `NegAssign` for `IntegerPolynomial` and `RationalPolynomial`, like FLINT's
  `fmpz_poly_neg` and `fmpq_poly_neg`. Negating by value or in place only flips signs, with no
  allocation. A `RationalPolynomial` negates its numerator and keeps its denominator, which stays
  canonical because the sign does not change the numerator's content.
- `ModPowerOf2Neg` and `ModPowerOf2NegAssign` for `UnsignedPolynomial<T>` and `NaturalPolynomial`,
  which negate a polynomial modulo $2^k$, like FLINT's `nmod_poly_neg` with the modulus $2^k$. As
  for every modular operation, the coefficients must already be reduced, and this is checked. Each
  nonzero coefficient $c$ becomes $2^k - c$, which is also nonzero, so the degree never changes.
- `ModPowerOf2Add`, `ModPowerOf2AddAssign`, `ModPowerOf2Sub`, and `ModPowerOf2SubAssign` for
  `UnsignedPolynomial<T>` and `NaturalPolynomial`, which add and subtract polynomials modulo $2^k$,
  like FLINT's `nmod_poly_add` and `nmod_poly_sub`, and `fmpz_mod_poly_add` and `fmpz_mod_poly_sub`,
  with the modulus $2^k$, taking each operand by value
  or by reference. Both operands' coefficients must already be reduced, and this is checked. The
  result is trimmed when the leading coefficients cancel modulo $2^k$.
- `ModNeg` and `ModNegAssign` for `UnsignedPolynomial<T>` modulo a `T` and `NaturalPolynomial`
  modulo a `Natural`, like FLINT's `nmod_poly_neg` and `fmpz_mod_poly_neg`. The coefficients must
  already be reduced, and this is checked. Each nonzero coefficient $c$ becomes $m - c$, so the
  degree never changes.
- `ModAdd`, `ModAddAssign`, `ModSub`, and `ModSubAssign` for `UnsignedPolynomial<T>` modulo a `T`
  and `NaturalPolynomial` modulo a `Natural`, like FLINT's `nmod_poly_add` and `nmod_poly_sub`, and
  `fmpz_mod_poly_add` and `fmpz_mod_poly_sub`, taking each polynomial, and a `Natural` modulus, by
  value or by reference. Both operands' coefficients must already be reduced, and
  this is checked. The result is trimmed when the leading coefficients cancel modulo $m$.
- `CanonicalizeUnit` and `CanonicalizeUnitAssign` for all four polynomial types, giving the
  canonical associate under the units of each polynomial ring. The units of the polynomials over
  the integers are $\pm 1$, so an `IntegerPolynomial` with a negative leading coefficient is
  negated; a `NaturalPolynomial` or `UnsignedPolynomial` is already canonical, so theirs is the
  identity; and the units of the polynomials over the rationals are the nonzero constants, so a
  nonzero `RationalPolynomial` becomes its monic multiple, as `make_monic` gives.
- `Add` and `AddAssign` for `NaturalPolynomial`, and `Add`, `AddAssign`, `Sub`, and `SubAssign` for
  `IntegerPolynomial`, like FLINT's `fmpz_poly_add` and `fmpz_poly_sub`, taking each operand by
  value or by reference. Taken by value, the longer operand's storage is reused, and subtracting a
  longer polynomial negates it in place. An `IntegerPolynomial` result is trimmed when the leading
  coefficients cancel; natural coefficients never cancel, so a sum of `NaturalPolynomial`s has the
  larger of the two degrees.
- `DivExact` and `DivExactAssign` for `IntegerPolynomial` by an `Integer`, like FLINT's
  `fmpz_poly_scalar_divexact_fmpz`, taking the polynomial and the divisor each by value or by
  reference. Every coefficient must be divisible by the divisor; it panics on a zero divisor.
- `Add` and `AddAssign` for `RationalPolynomial`, like FLINT's `fmpq_poly_add`, taking each operand
  by value or by reference. The sum is kept in lowest terms, dividing out only the factor that the
  denominators' GCD makes possible, and by value the storage of the operand with the longer
  numerator is reused.
- `Sub` and `SubAssign` for `RationalPolynomial`, like FLINT's `fmpq_poly_sub`, taking each
  operand by value or by reference, with the same reduction and storage reuse as `Add`. Subtracting
  a longer polynomial taken by value computes the reversed difference in its storage and negates
  it.
- Exhaustive and random `UnsignedPolynomial` generators, in `unsigned_polynomial::exhaustive` and
  `unsigned_polynomial::random`: `exhaustive_unsigned_polynomials` and `random_unsigned_polynomials`, each with
  `_with_degree`, `_min_degree`, `_degree_range`, and `_degree_inclusive_range` variants and a
  `_from_iterators` form that takes the coefficient and leading-coefficient iterators; and
  `striped_random_unsigned_polynomials`, with the same variants, whose coefficients have long runs of
  equal bits. They are built on the `_with_last` [`Vec`] generators above. The degree-bounded
  generators never produce the zero polynomial, which has no degree and so falls in no range.
  Unlike the bignum generators, none of them takes a mean bit count: a [`u64`] coefficient is
  uniform over its whole range.
- A new `enable_serde` feature, and with it malachite-base's first
  [serde](https://serde.rs/) support: `Serialize` and `Deserialize` for `UnsignedPolynomial`. A
  polynomial is its coefficients, so the encoding is the list of them and nothing around it —
  `x^2+3*x+2` is `[2,3,1]`, and the zero polynomial, which has no coefficients, is `[]`.
  Deserializing goes through `TryFrom` rather than building the value directly, so that it can
  re-check the one thing that makes a polynomial's representation unique: a list whose last
  coefficient is zero is rejected rather than quietly trimmed, since accepting it would build a
  polynomial that an equal one would not match.
- Fixed a bug in `random_hash_sets` and the rest of the `sets::random` [`HashSet`] generators,
  which under `no_std` returned a `hashbrown::HashSet` and under `std` — where the rest of the
  crate returns `std::collections::HashSet` — returned one too. The module gated its import on the
  `test_build` feature where its siblings gate on `std`, three otherwise character-identical
  blocks apart. It went unnoticed because malachite-base dev-depends on itself with `test_build`
  on, so the crate's own doctests unified the feature on and saw the right type; a downstream
  crate with default features got `exhaustive_hash_sets` and `random_hash_sets` returning
  different types. The fix also makes 31 `vecs::random` doctests reachable that had been silently
  skipped, and `build.sh` gained a step that runs the malachite-base doctests with `random` but
  without `test_build`, which is the configuration that would have caught it.
- `Ord` and `PartialOrd` for `UnsignedPolynomial`, comparing two polynomials by how they behave for
  large arguments: the greater one is the one that is eventually greater, $f(p, q) = \lim_{x \to
  \infty} \operatorname{cmp}(p(x), q(x))$. The coefficients are read as the numbers they are, so
  the values compared are the ones a polynomial over the integers would take, not ones reduced by
  any modulus. The limit always exists, since $p - q$ has finitely many roots and past the largest
  of them its sign is its leading coefficient's and never changes again; that also makes the order
  total and agreeing with `Eq`. No evaluation is needed to find it — a higher degree eventually
  outgrows a lower one whatever the coefficients, so the degrees decide first and the zero
  polynomial is least, and equal degrees are decided by the highest-degree coefficient at which the
  two differ. This is the order that makes the polynomials an ordered ring, and restricted to the
  constants it is the order on the [`u64`]s. It is deliberately not a well-order, and no order
  compatible with addition can be: $x > x - 1 > x - 2 > \ldots$ descends forever.
- Two new traits, `Height` and `HeightRef`. A value's height is the largest of the magnitudes it
  is built from: for a rational number $p/q$ in lowest terms it is $\max(|p|, q)$, the measure in
  which Diophantine approximation bounds are usually stated, and for something built out of
  several such values — a polynomial, or a complex number — it is the largest of their heights.
  `Height` has `to_height`, `into_height`, and `height_significant_bits`, the last of which is
  usually cheaper than materializing the height, bit length being monotone. `HeightRef` adds
  `height_ref`, which lends the height rather than building it; it is a separate trait because
  not every height is a value the type already holds.
- `Height` for `UnsignedPolynomial`: the largest of its coefficients, with the zero polynomial, having
  no coefficients, having height 0. This is `fmpz_poly_height` from `fmpz_poly/norms.c`, FLINT
  3.6.0, for nonnegative coefficients. Its `Output` is a [`u64`] rather than a
  [`Natural`](malachite_nz::natural::Natural), and it does not implement `HeightRef`, there being
  no clone to avoid.
- `ModIsReduced` and `ModPowerOf2IsReduced` for `UnsignedPolynomial`. A polynomial is reduced modulo
  $m$ when every one of its coefficients is, and asking that of every coefficient is asking it of
  the largest — so both are questions about the polynomial's height. `mod_is_reduced` compares the
  height against the modulus, and `mod_power_of_2_is_reduced` is
  `height_significant_bits() <= pow`, the same shape as the primitive integer implementation,
  which never builds the height at all since bit length is monotone. The zero polynomial, having
  no coefficients, is reduced modulo everything, including $2^0$.
- `exhaustive_unsigned_polynomials_reduced_mod_power_of_2`,
  `random_unsigned_polynomials_reduced_mod_power_of_2`, and
  `striped_random_unsigned_polynomials_reduced_mod_power_of_2`, generating the `UnsignedPolynomial`s that
  are reduced modulo $2^k$ — those whose coefficients are all less than $2^k$, for which
  `mod_power_of_2_is_reduced` returns `true`. Restricting the coefficients does not bound the
  degree, so the output is still infinite and degrees still spread out; only the coefficients are
  confined. The striped generator needs no separate restriction, a striped bit chunk $k$ bits wide
  being exactly a value below $2^k$: the chunk width is what makes the polynomial reduced. All
  three panic on a `pow` of 0, the only polynomial reduced modulo $2^0$ being the zero polynomial,
  which leaves no leading coefficient to choose.
- `exhaustive_unsigned_polynomials_reduced_mod`, `random_unsigned_polynomials_reduced_mod`, and
  `striped_random_unsigned_polynomials_reduced_mod`, the same for an arbitrary modulus rather than a
  power of 2: the `UnsignedPolynomial`s whose coefficients are all less than $m$, for which
  `mod_is_reduced` returns `true`. Where $m$ is a power of 2 the exhaustive one generates exactly
  what the power-of-2 version does, in the same order. The striped one differs from its power-of-2
  counterpart in needing two restrictions rather than one — an arbitrary $m$ is not a bit-width
  boundary, so the coefficients are striped values drawn from a range instead of bit chunks whose
  width already bounds them. All three panic on an `m` below 2: nothing is reduced modulo 0, and
  the only polynomial reduced modulo 1 is the zero polynomial, which leaves no leading coefficient
  to choose.
- `ModPowerOf2` and `ModPowerOf2Assign` for `UnsignedPolynomial`, reducing every coefficient modulo
  $2^k$. Both by-value and by-reference forms are provided, as for [`Natural`]. The result is
  always reduced, so `mod_power_of_2_is_reduced` holds for it and reducing again changes nothing.
  Reducing can lower the degree, and can give the zero polynomial: a leading coefficient that is a
  multiple of $2^k$ becomes zero, and a polynomial holds no trailing zero coefficients, so
  $4x^2 + 3$ modulo $4$ is the constant $3$ rather than a quadratic with a zero leading
  coefficient, and $4x^2 + 4x + 4$ modulo $4$ is zero. Interior zeros are untouched: only the
  leading ones are dropped.
- `Rem<u64>`, `RemAssign<u64>`, `Mod<u64>` and `ModAssign<u64>` for `UnsignedPolynomial`. Each reduces
  every coefficient modulo `m`, in by-value and by-reference forms. A `UnsignedPolynomial`'s
  coefficients are never negative, so `mod_op` and `%` agree everywhere and the mod-family names
  are the same operation. $p \% m$ is the polynomial whose $i$th coefficient is $p_i \% m$, which
  is `fmpz_poly_scalar_mod_fmpz` from `fmpz_poly/scalar_mod_fmpz.c`, FLINT 3.6.0, for nonnegative
  coefficients — and it is the remainder of dividing by the constant polynomial `m` under the
  convention that applies over the integers, where a remainder is bounded coefficient by
  coefficient rather than by degree. Over a field the answer would be 0 instead, a remainder there
  having to be of lower degree than the divisor. As for `ModPowerOf2`, reducing can lower the
  degree and can give the zero polynomial, since a leading coefficient that is a multiple of `m`
  becomes zero and a polynomial holds no trailing zero coefficients. Where `m` is a power of 2
  this agrees with `mod_power_of_2`, which reaches the same answer by masking rather than
  dividing. Panics on a zero divisor — including for the zero polynomial, which has no
  coefficients for the division to fail on.  ### malachite-nz
- A new `NaturalPolynomial` type, a univariate polynomial whose coefficients are [`Natural`]s, held
  as a [`Vec`] in ascending order of degree with no trailing zero — so the zero polynomial has no
  coefficients at all, which is what makes the representation unique and lets `Eq`, `Hash`, and
  `Debug` be derived. `from_coefficients_asc` normalizes a [`Vec`] by trimming trailing zeros;
  `coefficients_asc` lends the coefficients back and `into_coefficients_asc` hands them over;
  `degree` returns an `Option<u64>`, `None` for the zero polynomial, since zero has no degree
  rather than a degree of zero; `coefficient` lends a coefficient at any index, giving a reference
  to zero past the degree however far past, and `leading_coefficient` lends the last one, giving
  zero for the zero polynomial. `mutate_coefficient` allows a coefficient to be changed in place,
  growing the polynomial with zeros if the index is past the degree and trimming it afterwards, the
  way `Rational::mutate_numerator` does. `Zero` is implemented, with a `const` `ZERO`, and `one`
  and `two` are provided as functions rather than constants, since a nonzero constant polynomial
  owns a heap allocation. `From` is implemented for everything a [`Natural`] can be converted from.
- `Display` and `FromStr` for `NaturalPolynomial`, along with `to_string_with` and
  `from_string_with`, which name the variable with any `VarScheme` rather than the default `x`; and
  `ToLatex` and `ToTypst`, with `to_latex_string_with` and `to_typst_string_with`. The format is
  the one Azurite uses: terms in decreasing degree joined with `+`, an exponent of one elided, a
  coefficient of one elided, and `*` between a coefficient and its variable, so that `x^2+3*x+2`
  reads back as itself; the zero polynomial is `0`. `FromStr` accepts the terms in any order and
  tolerates a leading zero or an explicit `^1`, but rejects anything `Display` would never write.
  Neither LaTeX nor Typst writes the `*`; LaTeX braces an exponent of more than one digit and Typst
  parenthesizes it.
- Exhaustive and random `NaturalPolynomial` generators, in `natural_polynomial::exhaustive` and
  `natural_polynomial::random`: `exhaustive_natural_polynomials` and `random_natural_polynomials`,
  each with `_with_degree`, `_min_degree`, `_degree_range`, and `_degree_inclusive_range` variants
  and a `_from_iterators` form that takes the coefficient and leading-coefficient iterators; and
  `striped_random_natural_polynomials`, with the same variants. They are built on the `_with_last`
  [`Vec`] generators new to malachite-base. The degree-bounded generators never produce the zero
  polynomial, which has no degree and so falls in no range.
- A new `IntegerPolynomial` type, the same thing over [`Integer`]s, with the same functions plus
  `negative_one`. Its string format differs only in its signs: a term is joined to the one before
  it with `+` unless it already begins with `-`, a coefficient of `-1` is written as a bare `-`,
  and `FromStr` splits on a `-` while keeping it with the term that follows. Exhaustive, random,
  and striped random generators mirror the [`Natural`] ones.
- `From<UnsignedPolynomial>` for `NaturalPolynomial`, and `From<UnsignedPolynomial>` and
  `From<NaturalPolynomial>` for `IntegerPolynomial`: the widening conversions among the polynomial
  types, each of which loses nothing and cannot fail, since every [`u64`] is a [`Natural`] and
  every [`Natural`] is an [`Integer`]. The coefficients are converted one by one and the leading
  one stays nonzero, so the degree is unchanged and the written form is identical. The narrowing
  directions, which can fail, are `TryFrom`: `NaturalPolynomial` and `UnsignedPolynomial<T>` from
  `IntegerPolynomial`, and `UnsignedPolynomial<T>` from `NaturalPolynomial`. Each has a matching
  `ConvertibleFrom`, which checks the coefficients without allocating anything.
- `Serialize` and `Deserialize` for `NaturalPolynomial` and `IntegerPolynomial`, under the
  existing `enable_serde` feature. As for `UnsignedPolynomial`, the encoding is the coefficient list
  and nothing around it, each coefficient written the way a [`Natural`] or an [`Integer`] is, so
  that `x^2-3*x+2` is `["0x2","-0x3","0x1"]`; and a list whose last coefficient is zero is
  rejected rather than trimmed.
- `Ord` and `PartialOrd` for `NaturalPolynomial`, comparing two polynomials by how they behave for
  large arguments: the greater one is the one that is eventually greater, $f(p, q) = \lim_{x \to
  \infty} \operatorname{cmp}(p(x), q(x))$. The limit always exists, since $p - q$ has finitely many
  roots and past the largest of them its sign is its leading coefficient's and never changes again;
  that also makes the order total and agreeing with `Eq`. No evaluation is needed to find it — a
  higher degree eventually outgrows a lower one whatever the coefficients, so the degrees decide
  first and the zero polynomial is least, and equal degrees are decided by the highest-degree
  coefficient at which the two differ. This is the order that makes the polynomials an ordered
  ring, and restricted to the constants it is the order on the [`Natural`]s. It is deliberately not
  a well-order, and no order compatible with addition can be: $x > x - 1 > x - 2 > \ldots$ descends
  forever. A well-order weighing size against degree is a separate thing, and will live on a
  wrapper type rather than displace this one.
- `Ord` and `PartialOrd` for `IntegerPolynomial`, comparing two polynomials by how they behave for
  large arguments: the greater one is the one that is eventually greater, $f(p, q) = \lim_{x \to
  \infty} \operatorname{cmp}(p(x), q(x))$. Unlike over the [`Natural`]s, a higher degree alone does
  not settle it. A polynomial of higher degree does dominate, so the difference's leading
  coefficient is its own — but that coefficient may be negative, in which case the dominating
  polynomial runs off to $-\infty$ and is the *smaller* of the two, so $-x^3 < x^2$ and the zero
  polynomial sits above every polynomial with a negative leading coefficient. Equal degrees are
  decided by the highest-degree coefficient at which the two differ. This is the order that makes
  the polynomials an ordered ring, and restricted to the constants it is the order on the
  [`Integer`]s.
- `ShortlexIntegerPolynomial` and `ShortlexIntegerPolynomialRef`, wrappers supplying a second
  order: polynomials are compared first by degree and then, in case of a tie, by their coefficients
  from highest to lowest, with the zero polynomial first. This is FLINT's order for polynomials —
  what `fmpq_poly_cmp` implements, and the only polynomial ordering FLINT has, since there is no
  `fmpz_poly_cmp`. It differs from the bare [`Ord`] exactly where the degrees differ and the
  dominating polynomial's leading coefficient is negative: shortlex has $-x^3 > x^2$ where the
  asymptotic order has $-x^3 < x^2$. Neither is a well-order, and ordering by degree first does not
  make one: $x > x - 1 > x - 2 > \ldots$ all have degree 1, so the chain descends forever under
  either. No order restricting to the usual order on the constants can be a well-order, the
  [`Integer`]s not being well-ordered. The wrappers follow `ComparableGaussianInteger`: one owns
  its value, one borrows it, both dereference to the polynomial, and the owning one serializes
  transparently.
- `Height` and `HeightRef` for `NaturalPolynomial` and `IntegerPolynomial`: the largest of the
  magnitudes of the coefficients, the zero polynomial having height 0, which is
  `fmpz_poly_height` from `fmpz_poly/norms.c`, FLINT 3.6.0. The height is one of the coefficients,
  so `height_ref` lends it; an [`Integer`] holds its magnitude as a [`Natural`], so that works for
  signed coefficients too. `into_height` moves the coefficient out rather than cloning it.
- `Height` and `HeightRef` for `GaussianInteger`: the larger of the magnitudes of its real and
  imaginary parts, which is again already held and so can be lent.
- `ModIsReduced` and `ModPowerOf2IsReduced` for `NaturalPolynomial`, as for `UnsignedPolynomial`:
  both are questions about the height, since a polynomial is reduced exactly when its largest
  coefficient is. `mod_is_reduced` borrows the height through `HeightRef` rather than cloning it.
- `random_naturals_less_than_power_of_2` and `striped_random_naturals_less_than_power_of_2`,
  generating [`Natural`]s below $2^k$. A [`Natural`] below $2^k$ is one with no more than $k$
  significant bits, and such a [`Natural`] can be built directly out of that many random bits, so
  unlike `random_naturals_less_than`, which draws a [`Natural`] of the right bit length and
  rejects it when it is too large, nothing here is ever drawn and thrown away. The striped version
  takes its bits from a `StripedBitSource`.
- `exhaustive_natural_polynomials_reduced_mod_power_of_2`,
  `random_natural_polynomials_reduced_mod_power_of_2`, and
  `striped_random_natural_polynomials_reduced_mod_power_of_2`, generating the
  `NaturalPolynomial`s that are reduced modulo $2^k$ — those whose coefficients are all less than
  $2^k$, for which `mod_power_of_2_is_reduced` returns `true`. The random ones are built on the
  two generators above, so a coefficient is reduced by construction rather than by rejection.
  Restricting the coefficients does not bound the degree, so the output is still infinite. Unlike
  `random_natural_polynomials`, these take no mean bit count: the coefficients are uniform over
  the whole of $[0, 2^k)$. All three panic on a `pow` of 0, the only polynomial reduced modulo
  $2^0$ being the zero polynomial, which leaves no leading coefficient to choose. The exhaustive
  one enumerates the same polynomials in the same order as
  `exhaustive_unsigned_polynomials_reduced_mod_power_of_2`.
- `exhaustive_natural_polynomials_reduced_mod`, `random_natural_polynomials_reduced_mod`, and
  `striped_random_natural_polynomials_reduced_mod`, the same for an arbitrary modulus rather than
  a power of 2: the `NaturalPolynomial`s whose coefficients are all less than $m$, for which
  `mod_is_reduced` returns `true`. Unlike the power-of-2 versions, a coefficient here cannot be
  built reduced — $m$ is not a bit-width boundary, so a [`Natural`] of the right bit length may
  still be too large and has to be drawn again, though at most half of the draws are wasted since
  $m$ is more than half of the next power of 2. Where $m$ is a power of 2 the exhaustive one
  enumerates the same polynomials in the same order as the power-of-2 version, and as
  `exhaustive_unsigned_polynomials_reduced_mod`. The two random generators take `m` by reference, since
  they clone it once per coefficient source rather than consuming it. All three panic on an `m`
  below 2.
- `ModPowerOf2` and `ModPowerOf2Assign` for `NaturalPolynomial`, reducing every coefficient modulo
  $2^k$, in by-value and by-reference forms. As for `UnsignedPolynomial`, the result is always reduced
  and reducing can lower the degree, since a leading coefficient that is a multiple of $2^k$
  becomes zero and a polynomial holds no trailing zero coefficients. Unlike `UnsignedPolynomial`, there
  is no power wide enough to leave every polynomial alone: a [`Natural`] coefficient can exceed
  any $2^k$, so a $k$ past 64 is as meaningful as a small one, and there is no width short circuit
  to take.
- Performance: the multi-limb subtraction kernels behind `Natural`, `Integer`, and `Float`
  subtraction now compile to a chain of add-with-carry instructions, as the addition kernels do,
  rather than recomputing the borrow for every limb (25–35% faster kernels on aarch64), and the
  sum-and-difference step of Schönhage–Strassen polynomial multiplication makes one pass instead of
  two; together these make that multiplication about 13% faster. The small-prime FFT, used for
  large `Natural` multiplication and for polynomial multiplication, no longer rebuilds its
  precomputed tables, about 300 KB, on every call: they are converted at compile time and
  borrowed. This cut its fixed cost per call by about three quarters, and on 64-bit the FFT now
  takes over `Natural` multiplication and squaring from 389 limbs, down from 450 and 424.
- Performance: `mod_power_of_2` on primitive unsigned integers no longer tests for zero first. With
  a constant power the test was all that was left after inlining, and it stopped loops that use it
  from compiling branch-free; hexadecimal formatting of `Natural`s, for example, had become about
  20% slower.

### malachite-q

- A new `RationalPolynomial` type, a univariate polynomial whose coefficients are [`Rational`]s.
  It is represented the way FLINT's `fmpq_poly_t` is: an `IntegerPolynomial` numerator and a
  single positive [`Natural`] denominator, reduced so that the denominator shares no factor with
  the content of the numerator, with the zero polynomial given the denominator 1. One denominator
  for the whole polynomial rather than one per coefficient keeps the representation unique, so
  `Eq`, `Hash`, and `Debug` can be derived, and makes arithmetic a matter of integer polynomial
  arithmetic and one rational reduction. `numerator_ref` and `denominator_ref` lend the two parts,
  `into_numerator_and_denominator` hands them over, and `from_numerator_and_denominator` builds a
  polynomial from a pair, canonicalizing it.
- The `RationalPolynomial` coefficient functions. Because no [`Rational`] coefficient exists in
  memory to point at, these differ from their `NaturalPolynomial` counterparts: `coefficient` and
  `leading_coefficient` return a [`Rational`] by value rather than a reference, and where
  `NaturalPolynomial` lends a slice through `coefficients_asc`, `RationalPolynomial` has
  `to_coefficients_asc` and `into_coefficients_asc`, both of which build a [`Vec`].
  `from_coefficients_asc` takes a [`Vec`] of [`Rational`]s, clearing their denominators into one;
  `mutate_coefficient` materializes the coefficient, runs the closure on it, and rebuilds.
  `degree`, `Zero`, `one`, `two`, `negative_one`, and `From` behave as they do for the other
  polynomial types.
- `mutate_numerator`, `mutate_denominator`, and `mutate_numerator_and_denominator` for
  `RationalPolynomial`, as for `Rational`: each passes the numerator, the denominator, or both to a
  closure and reduces the polynomial when the closure returns, the counterpart of writing through
  FLINT's `fmpq_poly_numref` and `fmpq_poly_denref`.
- `Display`, `FromStr`, `ToLatex`, and `ToTypst` for `RationalPolynomial`, with the same
  `_with` variants, writing each coefficient as a [`Rational`] does: `1/2*x+1/3` in plain text,
  `\frac{1}{2}x+\frac{1}{3}` in LaTeX, and `frac(1, 2)x+frac(1, 3)` in Typst. Exhaustive, random,
  and striped random generators mirror the ones in malachite-nz.
- `From<UnsignedPolynomial>`, `From<NaturalPolynomial>`, and `From<IntegerPolynomial>` for
  `RationalPolynomial`, completing the widening conversions among the polynomial types. The
  `IntegerPolynomial` one is free: a `RationalPolynomial` is a numerator and a denominator, and an
  `IntegerPolynomial` is already the numerator it needs, so it is moved rather than copied and the
  denominator is 1 — a pair that is canonical whatever the numerator is, since everything is
  coprime with 1, so no content or GCD is computed. The other two convert their coefficients and
  then take that path. The narrowing directions, `IntegerPolynomial`, `NaturalPolynomial`, and
  `UnsignedPolynomial<T>` from `RationalPolynomial`, are `TryFrom`, each with a matching
  `ConvertibleFrom`; the `IntegerPolynomial` check only compares the denominator with 1.
- `Serialize` and `Deserialize` for `RationalPolynomial`, under the existing `enable_serde`
  feature. Unlike the other polynomial types, this one writes both of the parts it is made of
  rather than a coefficient list: `1/2*x+1/3` is `{"n":["0x2","0x3"],"d":"0x6"}`. Writing the
  coefficients instead would make the encoding uniform with the others, but it would also throw
  away the shared denominator and make deserializing clear every coefficient's denominator over
  again. Deserializing re-checks all three conditions that make the pair canonical — a nonzero
  denominator, a denominator of 1 for the zero polynomial, and a numerator whose content shares
  no factor with the denominator — the way deserializing a [`Rational`] does.
- `Ord` and `PartialOrd` for `RationalPolynomial`, comparing two polynomials by how they behave
  for large arguments, as the other polynomial types do: $f(p, q) = \lim_{x \to \infty}
  \operatorname{cmp}(p(x), q(x))$. As over the [`Integer`]s, a dominating polynomial with a
  negative leading coefficient runs off to $-\infty$ and is the smaller of the two.
  Nothing is reduced along the way and the difference is never formed. Writing the two as $P/a$
  and $Q/b$ with $a, b > 0$, the deciding sign is that of the leading coefficient of $bP - aQ$,
  and the $ab$ underneath it is positive and so irrelevant — so a coefficient comparison is one of
  $b P_i$ against $a Q_i$, with no GCD, no LCM, and no common denominator built. The screens, in
  order: degrees settle it with no arithmetic at all; equal denominators cancel, which covers
  every pair of integer-coefficient polynomials; a denominator of 1 scales nothing; within a
  coefficient, differing signs settle it outright, since a positive denominator leaves a sign
  alone; and the two products' bit counts settle it whenever they are more than one apart, a
  product's bit count being the sum of its factors' give or take one. Everything derived from the
  denominators is computed once, outside the loop.
- `ShortlexRationalPolynomial` and `ShortlexRationalPolynomialRef`, wrappers supplying the order
  FLINT gives polynomials: first by degree, then by coefficients from highest to lowest, with the
  zero polynomial first. This is what `fmpq_poly_cmp` implements, so it is the wrapper rather than
  the bare type that matches FLINT. It differs from the bare [`Ord`] exactly where the degrees
  differ and the dominating polynomial's leading coefficient is negative. Once the degrees agree
  the two orders are identical, so they share one coefficient comparison — the reduction-free one
  above, which is also the shape `_fmpq_poly_cmp` uses.
- `Height` and `HeightRef` for `Rational` — the trait forms of the methods it already had, plus
  the new `height_ref`, which lends whichever of the numerator and denominator is the larger
  rather than cloning it — and for `GaussianRational`, whose height is the larger of its two
  parts' heights and so is one of four stored magnitudes.
- `Height` for `RationalPolynomial`: the largest of the heights of its coefficients, with the zero
  polynomial taking the height of the rational number 0, which is 1. This is the one type in the
  family that cannot implement `HeightRef`. The coefficients share one denominator, and a
  coefficient's numerator may still have a factor in common with it even when the polynomial as a
  whole is canonical — `1/2*x+1/3` is stored as `(3*x+2)/6`, so the largest number it holds is 6,
  while its height is 3 — so every coefficient has to be reduced before its height is known, and
  the answer is not among the values the polynomial holds.

### malachite-float

- The first hyperbolic function: `Cosh` and `CoshAssign` (new traits in malachite-base) for
  `Float`, with the usual `cosh_prec_round`, `cosh_prec`, `cosh_round`, and `_ref`/`_assign`
  variants, and `primitive_float_cosh`: a port of `mpfr_cosh`, computing
  $\cosh x = (e^x + e^{-x})/2$. Where $e^x$ overflows but $\cosh x \approx e^x/2$ does not (an
  interval of width $\log 2$ just below the overflow threshold, which MPFR's wider intermediate
  exponent range covers), $e^x/2$ is computed as $e^{x/2} \cdot e^{x/2}/2$, so the result is
  finite and correctly rounded right up to the point where it overflows.
- `cosh_rational_prec_round` and `cosh_rational_prec` (with `_ref` variants), the correctly
  rounded hyperbolic cosine of a `Rational` as a `Float`, and `primitive_float_cosh_rational`.
  Since $\cosh$ is even and increasing in $|x|$, $|x|$ is bracketed between two `Float`s whose
  hyperbolic cosines are compared, as for `exp_rational_prec_round`.
- `Sinh` and `SinhAssign` (new traits in malachite-base) for `Float`, with the usual
  `sinh_prec_round`, `sinh_prec`, `sinh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_sinh`: a port of `mpfr_sinh`, computing $\sinh x = (e^x - e^{-x})/2$ with the
  working precision raised by the cancellation for small $|x|$. It shares the near-overflow
  handling of `cosh`, so the result is finite and correctly rounded right up to the point where it
  overflows, with one exponential where MPFR's overflow branch computes three.
- `sinh_rational_prec_round` and `sinh_rational_prec` (with `_ref` variants), the correctly
  rounded hyperbolic sine of a `Rational` as a `Float`, and `primitive_float_sinh_rational`.
  Since $\sinh$ is increasing, $x$ is bracketed between two `Float`s; a small $x$ is instead
  bracketed by partial sums of the series, all of whose terms share its sign, which also handles
  inputs too small to be `Float`s, whose hyperbolic sines underflow.
- `SinhCosh` and `SinhCoshAssign` (new traits in malachite-base) for `Float`, with the usual
  `sinh_cosh_prec_round`, `sinh_cosh_prec`, `sinh_cosh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_sinh_cosh`: a port of `mpfr_sinh_cosh`, computing both values from one
  exponential. It also takes the small-input shortcuts of `sinh` and `cosh`, and raises its working
  precision for the cancellation at small $|x|$, neither of which `mpfr_sinh_cosh` does.
- `sinh_cosh_rational_prec_round` and `sinh_cosh_rational_prec` (with `_ref` variants), the
  correctly rounded hyperbolic sine and cosine of a `Rational` as `Float`s, together, and
  `primitive_float_sinh_cosh_rational`. The input is bracketed between two `Float`s whose
  hyperbolic sines and cosines are computed together; a small input takes the separate series and
  underflow paths of `sinh_rational_prec_round` and `cosh_rational_prec_round`.
- `Tanh` and `TanhAssign` (new traits in malachite-base) for `Float`, with the usual
  `tanh_prec_round`, `tanh_prec`, `tanh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_tanh`: a port of `mpfr_tanh`, computing $\tanh x = (e^{2x}-1)/(e^{2x}+1)$. Where
  MPFR rounds a result close to $\pm1$ from $\pm1$ directly, the closeness is checked first, and
  when the output precision is too high for it to be certain the result is computed from
  $-\operatorname{expm1}(-2x)/(2+\operatorname{expm1}(-2x))$; and a precise input does not raise
  the working precision, since doubling a `Float` is exact.
- `tanh_rational_prec_round` and `tanh_rational_prec` (with `_ref` variants), the correctly rounded
  hyperbolic tangent of a `Rational` as a `Float`, and `primitive_float_tanh_rational`. Since
  $\tanh$ is increasing, $x$ is bracketed between two `Float`s; a small $x$ is instead bracketed
  by series bounds on $\sinh x$ and $\cosh x$, which also handles inputs too small to be `Float`s,
  whose hyperbolic tangents underflow.
- `Sech` and `SechAssign` (new traits in malachite-base) for `Float`, with the usual
  `sech_prec_round`, `sech_prec`, `sech_round`, and `_ref`/`_assign` variants, and
  `primitive_float_sech`: a port of `mpfr_sech`, computing $1/\cosh x$. Where $\cosh x$ overflows
  but $\operatorname{sech} x$ is still representable, or must be rounded with the underflow rules
  (inputs of magnitude near $7.4\times10^8$), it is computed instead as $2e^{-|x|}/(1+e^{-2|x|})$,
  from $e^{-|x|/2}$ scaled into range by an exact power of 2.
- `sech_rational_prec_round` and `sech_rational_prec` (with `_ref` variants), the correctly rounded
  hyperbolic secant of a `Rational` as a `Float`, and `primitive_float_sech_rational`. Since
  $\operatorname{sech}$ is even and decreasing in $|x|$, $|x|$ is bracketed between two `Float`s;
  a small $x$ is instead bracketed by the reciprocals of series bounds on $\cosh x$.
- `Csch` and `CschAssign` (new traits in malachite-base) for `Float`, with the usual
  `csch_prec_round`, `csch_prec`, `csch_round`, and `_ref`/`_assign` variants, and
  `primitive_float_csch`: a port of `mpfr_csch`, computing $1/\sinh x$. As with `sech`, where
  $\sinh x$ overflows but $\operatorname{csch} x$ is still representable, or must be rounded with
  the underflow rules, it is computed instead as $2e^{-|x|}/(1-e^{-2|x|})$ by the same exact
  scaling; a reciprocal at the top of the exponent range is decided from an exact bracket.
- `csch_rational_prec_round` and `csch_rational_prec` (with `_ref` variants), the correctly rounded
  hyperbolic cosecant of a `Rational` as a `Float`, and `primitive_float_csch_rational`. A tiny $x$
  is rounded from $1/x$ directly, a small one is bracketed by the reciprocals of series bounds on
  $\sinh x$ (which also handles inputs too small to be `Float`s, whose hyperbolic cosecants
  overflow), and otherwise $x$ is bracketed between two `Float`s, $\operatorname{csch}$ being
  decreasing on each side of 0.
- `Coth` and `CothAssign` (new traits in malachite-base) for `Float`, with the usual
  `coth_prec_round`, `coth_prec`, `coth_round`, and `_ref`/`_assign` variants, and
  `primitive_float_coth`: a port of `mpfr_coth`, computing $1/\tanh x$. Where the result is close
  to $\pm1$, it is rounded from $\pm1$ using a bound on $|\coth x| - 1$ derived from $x$, rather
  than from the computed reciprocal; a reciprocal at the top of the exponent range is decided from
  an exact bracket.
- `coth_rational_prec_round` and `coth_rational_prec` (with `_ref` variants), the correctly rounded
  hyperbolic cotangent of a `Rational` as a `Float`, and `primitive_float_coth_rational`. A tiny $x$
  is rounded from $1/x$ directly, a small one is bracketed by quotients of series bounds on
  $\cosh x$ and $\sinh x$ (which also handles inputs too small to be `Float`s, whose hyperbolic
  cotangents overflow), a large one is rounded from $\pm1$, and otherwise $x$ is bracketed between
  two `Float`s, $\coth$ being decreasing on each side of 0.
- `Asinh` and `AsinhAssign` (new traits in malachite-base) for `Float`, with the usual
  `asinh_prec_round`, `asinh_prec`, `asinh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_asinh`: a port of `mpfr_asinh`, computing
  $\operatorname{asinh} x = \ln(\sqrt{x^2+1}+|x|)$ with the sign of $x$. Where $x^2$ would
  overflow (inputs of magnitude above $2^{2^{29}}$, which MPFR's wider intermediate exponent range
  covers), it is computed instead as $\ln|x| + \ln 2$, which differs from the true value by less
  than $2^{-2^{30}}$, so the result is correctly rounded across the whole exponent range.
- `asinh_rational_prec_round` and `asinh_rational_prec` (with `_ref` variants), the correctly
  rounded inverse hyperbolic sine of a `Rational` as a `Float`, and
  `primitive_float_asinh_rational`. Since $\operatorname{asinh}$ is increasing, $x$ is bracketed
  between two `Float`s; a small $x$ is instead bracketed by partial sums of its alternating series,
  a tiny one is rounded from $x$ itself, and an $x$ too large to be a `Float` is rounded from
  $\ln 2|x|$, from which the result differs by less than $1/(4x^2)$.
- `Acosh` and `AcoshAssign` (new traits in malachite-base) for `Float`, with the usual
  `acosh_prec_round`, `acosh_prec`, `acosh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_acosh`: a port of `mpfr_acosh`, computing
  $\operatorname{acosh} x = \ln(\sqrt{x^2-1}+x)$ for $x \geq 1$ (and NaN below 1). Where $x^2$
  would overflow, it is computed instead as $\ln x + \ln 2$, as for `asinh`, so the result is
  correctly rounded across the whole exponent range.
- `acosh_rational_prec_round` and `acosh_rational_prec` (with `_ref` variants), the correctly
  rounded inverse hyperbolic cosine of a `Rational` as a `Float` (NaN below 1), and
  `primitive_float_acosh_rational`. Since $\operatorname{acosh}$ is increasing, $x$ is bracketed
  between two `Float`s; an $x = 1 + t$ very close to 1 is instead decided by the bracket
  $\sqrt{2t - t^2/3} < \operatorname{acosh} x < \sqrt{2t}$, and an $x$ too large to be a `Float` is
  rounded from $\ln 2x$, from which the result differs by less than $1/x^2$.
- `Atanh` and `AtanhAssign` (new traits in malachite-base) for `Float`, with the usual
  `atanh_prec_round`, `atanh_prec`, `atanh_round`, and `_ref`/`_assign` variants, and
  `primitive_float_atanh`: a port of `mpfr_atanh` (with $\pm\infty$ at $\pm1$ and NaN beyond), using
  its Taylor series for small $x$, but computing $\operatorname{atanh} x$ elsewhere as
  $\frac{1}{2}\ln(1 + \frac{2x}{1-x})$ rather than MPFR's $\frac{1}{2}\ln\frac{1+x}{1-x}$, which
  avoids the precision lost to the logarithm of a quotient near 1.
- `atanh_rational_prec_round` and `atanh_rational_prec` (with `_ref` variants), the correctly
  rounded inverse hyperbolic tangent of a `Rational` as a `Float`, and
  `primitive_float_atanh_rational`. For $x = n/d$, $\operatorname{atanh} x$ is half the
  logarithm of the exact `Rational` $(d+n)/(d-n)$; a small $x$ is instead bracketed by partial sums
  of its series and their remainder bounds, and a tiny one is rounded from $x$ itself.
- `Asech` and `AsechAssign` (new traits in malachite-base) for `Float`, with the usual
  `asech_prec_round`, `asech_prec`, `asech_round`, and `_ref`/`_assign` variants, the `Rational`
  forms `asech_rational_prec_round` and `asech_rational_prec` (with `_ref` variants), and
  `primitive_float_asech` and `primitive_float_asech_rational`: the inverse hyperbolic secant,
  which MPFR does not provide. For $\frac{1}{2} \leq x < 1$ it is computed as $\ln(1+u)$ with
  $u = (t + \sqrt{t(1+x)})/x$ and the exact $t = 1-x$, avoiding the ill-conditioned $1/x$; below
  $\frac{1}{2}$ as $\ln(1+\sqrt{1-x^2}) - \ln x$, which also covers inputs whose reciprocal
  would overflow. The `Rational` form is $\operatorname{acosh}(1/x)$, the reciprocal being exact.
- `Acsch` and `AcschAssign` (new traits in malachite-base) for `Float`, with the usual
  `acsch_prec_round`, `acsch_prec`, `acsch_round`, and `_ref`/`_assign` variants, the `Rational`
  forms `acsch_rational_prec_round` and `acsch_rational_prec` (with `_ref` variants), and
  `primitive_float_acsch` and `primitive_float_acsch_rational`: the inverse hyperbolic cosecant,
  which MPFR does not provide. Since the inverse hyperbolic sine is well-conditioned, it is computed
  as $\operatorname{asinh}(1/x)$ from the rounded reciprocal; when $x$ is a power of 2 the reciprocal
  is exact and the result is taken from `asinh` directly, and for inputs so small that $1/x$ would
  overflow it is $\ln 2 - \ln|x|$. The `Rational` form is $\operatorname{asinh}(1/x)$, the
  reciprocal being exact.
- `Acoth` and `AcothAssign` (new traits in malachite-base) for `Float`, with the usual
  `acoth_prec_round`, `acoth_prec`, `acoth_round`, and `_ref`/`_assign` variants, the `Rational`
  forms `acoth_rational_prec_round` and `acoth_rational_prec` (with `_ref` variants), and
  `primitive_float_acoth` and `primitive_float_acoth_rational`: the inverse hyperbolic cotangent,
  which MPFR does not provide. It is computed as $\frac{1}{2}\ln(1 + 2/(|x|-1))$ with the sign of
  $x$, $|x| - 1$ being exact for $|x| < 2$, rather than as $\operatorname{atanh}(1/x)$, which would be
  ill-conditioned near $|x| = 1$; when $x$ is a power of 2 the reciprocal is exact and the result is
  taken from `atanh` directly. The `Rational` form is $\operatorname{atanh}(1/x)$, the reciprocal
  being exact.

### Documentation

- Fixed ten `Float` logarithm doc comments whose set braces did not render. Rustdoc runs doc
  comments through Markdown before KaTeX sees them, and Markdown drops a backslash before ASCII
  punctuation, so a `\{` written in a math span reached KaTeX as a bare `{`, which groups silently
  instead of being typeset; `$x\in\{\pm\infty,\pm0.0\}$` was rendering without its braces. A new
  `math-escape-check.py`, run as part of `additional-lints.sh`, now fails the lint sweep on any
  math span whose backslash would not survive Markdown — including the `\%`, `\$`, `\#`, and `\&`
  cases, where the bare character starts a comment, ends the span, or is a macro parameter.

## 0.12.0 — 2026-09-20

### Breaking and behavioral changes

- `PrimitiveInt` and `PrimitiveFloat` have gained supertraits, so a type outside Malachite that
  implements either of them must now implement those too. Both gained `AbsSquared`,
  `AbsSquaredAssign`, `Conjugate`, `ConjugateAssign`, `IsGaussianInteger`, `IsReal`, `IsUnit`,
  `CanonicalizeUnit`, `CanonicalizeUnitAssign`, and `CanonicalUnitIPow`; `PrimitiveInt` also
  gained `IsPowerOf2`, and `PrimitiveFloat` also gained `DottieNumber`. Code that uses these
  traits only as bounds is unaffected, and gains the new methods on every primitive type.
- The `malachite` crate now enables the `floats` feature by default, so `Float` and the `float`
  module are re-exported at its root. This costs nothing to compile, since `malachite-float` was
  already being built by every default build, but a glob import of `malachite` alongside another
  `Float` is now ambiguous.
- The `malachite` crate's `std`, `random`, `enable_serde`, and `32_bit_limbs` features no longer
  drag the optional sub-crates into the build; each now configures whichever of
  `naturals_and_integers`, `rationals`, and `floats` is enabled. Those three build on one another
  in turn, so asking for `floats` alone is now enough to get a usable `Float`. A build combining
  `--no-default-features` with only a modifier feature, such as `--features std`, now gets
  malachite-base alone instead of the whole workspace.

### malachite-base

- New traits for complex types downstream (nothing in malachite-base implements them): the
  constant traits `I` and `NegativeI`, and the conversion traits `ImaginaryFrom` and
  `ImaginaryInto`.
- New `AbsSquared` and `AbsSquaredAssign` traits for computing the squared absolute value of a
  number, $|x|^2$, implemented for all numeric types. For real types this is the same as
  squaring; for `GaussianInteger` and `GaussianRational`, `abs_squared` is the sum of the
  squares of the real and imaginary parts (the norm), returned as an `Integer` or `Rational`
  respectively, and `abs_squared_assign` replaces the value with the purely real $|x|^2$
  embedded in the same type. Both traits are supertraits of `PrimitiveInt` and
  `PrimitiveFloat`.
- New `Conjugate` and `ConjugateAssign` traits for computing the complex conjugate of a number,
  implemented for all numeric types. A real number is its own conjugate, so for the real types
  these are the identity; the trivial implementations let generic code use conjugation
  uniformly. For `GaussianInteger` and `GaussianRational` the sign of the imaginary part is
  flipped. Both traits are supertraits of `PrimitiveInt` and `PrimitiveFloat`.
- New `IsGaussianInteger` and `IsReal` traits alongside `IsInteger`, implemented for all
  primitive types (and, in the other crates, all bignum types). For every type,
  `x.is_integer() == x.is_gaussian_integer() && x.is_real()`; for floating-point types, `NaN`
  and the infinities are neither real nor Gaussian integers.
- New `MulI`, `MulIAssign`, `DivI`, and `DivIAssign` traits for multiplying or dividing a number
  by $i$, the imaginary unit — quarter turns in the complex plane, which need no multiplication.
  Nothing in malachite-base implements them; `GaussianInteger` and `GaussianRational` do.
- New `IsUnit`, `CanonicalUnitIPow`, `CanonicalizeUnit`, and `CanonicalizeUnitAssign` traits,
  ports of FLINT's `fmpzi_is_unit`, `fmpzi_canonical_unit_i_pow`, and `fmpzi_canonicalise_unit`:
  a unit test, and canonicalization of a complex number under multiplication by $\pm 1$ and
  $\pm i$, choosing the associate whose argument lies in $(-\pi/4, \pi/4]$. They are
  implemented for all numeric types, so that generic code can normalize associates uniformly:
  for a real type the units are $\pm 1$ (1 alone for unsigned types, and every finite nonzero
  value for floats), the canonical form is the absolute value, and the power of $i$ is 2 for
  negative values and 0 otherwise. All four are supertraits of `PrimitiveInt` and
  `PrimitiveFloat`.
- `IsPowerOf2` is now implemented for the signed primitive integers (negative values are never
  powers of 2), and is a supertrait of `PrimitiveInt` rather than only of `PrimitiveUnsigned`.

### malachite-nz

- Multiplying a `Natural`, `Integer`, `Rational`, or `Float` by itself through aliased
  references (`&x * &x`) now routes to the squaring algorithm, which is faster, and adding a
  `Float` to itself through aliased references routes to a doubling shift. This extends an
  existing convention: several operations, such as `Integer` and `Natural` addition and
  `Natural`'s modular operations, already detect aliased operands and take shortcuts.
- A new `GaussianInteger` type, parallel to `Natural` and `Integer`: a pair of public `Integer`
  fields `real` and `imaginary`, always valid. So far it has the constants 0, 1, 2, -1, i, and
  -i; `Display` and `FromStr` (strict about term structure, permissive about degenerate
  coefficients like `"1i"` and `"0i"`); blanket `From` and `ImaginaryFrom` conversions from
  every type that converts to `Integer`; serde support; and exhaustive, random, and
  striped-random generators, wired into the demo, benchmark, and property-test machinery.
  `GaussianInteger` also implements `IsInteger`, `IsGaussianInteger`, and `IsReal` (and
  `Named`), and `Natural` and `Integer` implement the two new traits (trivially).
- The first arithmetic operations for the Gaussian types: `Neg` and `NegAssign` (negating both
  parts), `Conjugate` and `ConjugateAssign` (flipping the sign of the imaginary part), and
  componentwise addition and subtraction — `Add`, `Sub`, `AddAssign`, and `SubAssign`, in all
  the usual ownership variants — and multiplication (`Mul` and `MulAssign`) for
  `GaussianInteger` and `GaussianRational`. `GaussianInteger` multiplication uses FLINT's
  `fmpzi_mul` strategy: double-word arithmetic when all four parts fit in a signed word, a
  three-multiplication Karatsuba scheme for large balanced operands, and the fused
  `mul_add_mul`/`mul_sub_mul` kernels otherwise; `GaussianRational` multiplication uses the
  fused kernels. Both types also implement `Square` and `SquareAssign`; `GaussianInteger`
  squaring uses FLINT's `fmpzi_sqr` strategy, which prefers squarings over general
  multiplications and short-circuits purely real and purely imaginary values, and
  `GaussianRational` squaring uses the same $a^2 - b^2$, $2ab$ scheme, profiting from the fact
  that squaring a reduced fraction requires no GCD computations. Multiplying a Gaussian value
  by itself through aliased references routes to the squaring algorithm automatically. Both
  types also implement iterator `Sum` and `Product` (by value and by reference), mirroring
  their component types' strategies: `GaussianInteger` sums by accumulating with `+=` like
  `Integer`, `GaussianRational` sums in a balanced binary-tree order like `Rational`, which
  tends to keep intermediate denominators small, and both types multiply in a balanced
  binary-tree order, short-circuiting to zero when any factor is zero, like all four real
  bignum types.
- `OrdAbs` and `PartialOrdAbs` implementations for `GaussianInteger` (and, in malachite-q, for
  `GaussianRational`), comparing absolute values — distances from the origin. Componentwise and
  crosswise part comparisons decide most cases; the squared absolute values are only computed
  when both pairings strictly conflict.
- The full `PartialEq` matrix for the Gaussian types, completing the equality-operator
  convention that mixed-type comparisons get a full matrix: `GaussianInteger` can be compared
  with `Integer`, `Natural`, primitive integers, and primitive floats;
  `GaussianRational` (in malachite-q) with all of those plus `Rational` and `GaussianInteger`;
  and `Float` (in malachite-float) with both Gaussian types. All comparisons work in both
  directions. A Gaussian value equals a real one exactly when its imaginary part is zero and
  its real part is equal; no Gaussian value equals an infinity or NaN.
- The same matrix for `EqAbs`, testing whether absolute values — for complex numbers, distances
  from the origin — are equal, so that $3+4i$ is equal in absolute value to $5$. Comparisons
  against other Gaussian values delegate to the `OrdAbs` screens, and comparisons against real
  values only compute squared absolute values when both components are smaller in absolute
  value than the real operand, mirroring the `OrdAbs` strategy of computing squares only as a
  last resort. A non-integer float can never equal a Gaussian integer's absolute value (its odd
  mantissa squares to an odd numerator), and infinities and NaN are never equal in absolute
  value to anything.
- The same matrix for `PartialOrdAbs`, ordering by absolute value, so that $3+4i$ is greater in
  absolute value than $4$ and less than $6$. The screens are the ordering counterparts of the
  `EqAbs` ones: against a real value, a Gaussian value with two nonzero components is greater in
  absolute value unless both components are smaller in absolute value than the real operand,
  and only then are the squared absolute values compared; comparisons with a float square the
  float exactly (as an odd square times a power of two, or as a `Rational`) rather than
  rounding. NaN is incomparable to everything, and the infinities are greater in absolute value
  than every Gaussian value.
- `PowerOf2` and `IsPowerOf2` for the Gaussian types: `GaussianInteger::power_of_2(k)` and
  `GaussianRational::power_of_2(k)` (the latter also for negative `k`) produce purely real
  powers of 2, and `is_power_of_2` is true only for purely real, positive powers of 2 — $i$ and
  its multiples do not count. `Integer` also gains `IsPowerOf2`, which `Natural` and `Rational`
  already had; negative integers are never powers of 2 (and, in malachite-base, so does every
  signed primitive integer).
- `Shl` and `ShlAssign` for `GaussianInteger` by any unsigned primitive integer, shifting both
  parts (multiplying by a power of 2), in value, reference, and in-place variants. Signed shift
  amounts are deliberately not supported for `GaussianInteger`, since a negative amount would
  be a right shift and exact division by a power of 2 is not generally possible; in malachite-q,
  `GaussianRational` supports both unsigned and signed shift amounts, a negative amount dividing
  both parts exactly, and likewise `Shr` and `ShrAssign` by unsigned and signed amounts.
- `MulI`/`MulIAssign` and `DivI`/`DivIAssign` for both Gaussian types: multiplying by $i$ maps
  $a + bi$ to $-b + ai$ and dividing by $i$ maps it to $b - ai$, by swapping the parts and
  negating one of them.
- `Reciprocal` and `ReciprocalAssign` for `GaussianRational`: the conjugate divided by the squared
  absolute value, with purely real and purely imaginary values reducing to a single `Rational`
  reciprocal. Panics on zero, like `Rational`'s.
- `Div`, `DivAssign`, and `CheckedDiv` for `GaussianRational` in all the usual ownership
  variants. A purely real divisor divides both parts, a purely imaginary divisor does the same
  and then turns the result a quarter turn, and any other divisor multiplies by its reciprocal
  using the fused multiplication kernels. Division by zero panics; `checked_div` returns `None`.
- `IsUnit`, `CanonicalUnitIPow`, `CanonicalizeUnit`, and `CanonicalizeUnitAssign` for both
  Gaussian types, matching FLINT's choices tie for tie, and for `Natural`, `Integer` (and, in
  the other crates, `Rational` and `Float`), where canonical unit form is the absolute value.
  `GaussianInteger`'s units are $\pm 1$ and $\pm i$; `GaussianRational` is a field, so its
  units are the nonzero values.
- `SignificantBits` for both Gaussian types, summing the significant bits of the real and
  imaginary parts, and `GaussianInteger::max_significant_bits`, the larger of the two counts,
  which is FLINT's `fmpzi_bits` and the size measure its algorithm selection uses.
- `DivExact` and `DivExactAssign` for `GaussianInteger`, a port of FLINT's `fmpzi_divexact`: a
  purely real divisor divides both parts, a purely imaginary one does the same and turns the
  result a quarter turn, quotients below $2^{45}$ are recovered by rounding a double-precision
  evaluation of $x\bar{y}/N(y)$ (exact under the divisibility contract, with the operands scaled
  down above 500 bits), and larger quotients go through the exact conjugate-and-norm formula.
  Like the other `div_exact`s, an inexact division may panic or return a meaningless result.
- `DivRem` and `DivAssignRem` for `GaussianInteger`, a port of FLINT's `fmpzi_divrem`: the
  quotient is the exact quotient with each part rounded to the nearest integer, ties up, so the
  remainder satisfies $N(r) \leq N(y)/2$ (the Euclidean division of the Gaussian integers), and
  a dividend more than two bits smaller than the divisor short-cuts to quotient zero.
- The `/`, `/=`, `%`, and `%=` operators and `CheckedDiv` for `GaussianInteger`, with the same
  nearest-quotient rounding as `div_rem`; `/` skips computing the remainder.
- `GaussianInteger::remove_one_plus_i` and `remove_one_plus_i_assign`, a port of FLINT's
  `fmpzi_remove_one_plus_i`: they divide out the largest power of $1 + i$, the Gaussian prime
  above 2, by shifting out the common power of 2, fixing up the unit, and dividing once more by
  $1 + i$ when the parts share a 2-adic valuation, returning the exponent; zero stays zero with
  exponent 0.
- `Gcd` and `GcdAssign` for `GaussianInteger`, a port of FLINT's `fmpzi_gcd` without its lattice
  tier: once all four parts fit in 50 bits the Euclidean algorithm runs entirely in double
  precision, and until then it runs over an approximate nearest-quotient division. The result is
  in canonical unit form, so it is unique; $\gcd(0, 0) = 0$.
- `MulIPow` and `MulIPowAssign` traits in `malachite-base`, multiplication by $i^k$ for a `u64`
  exponent $k$ (only $k$ modulo 4 matters, and $i^{-k} = i^{3k}$), implemented for
  `GaussianInteger` and `GaussianRational` as a port of FLINT's `fmpzi_mul_i_pow_si`;
  `canonicalize_unit` is now defined through it.
- `Pow<u64>` and `PowAssign<u64>` for `GaussianInteger`, a port of FLINT's `fmpzi_pow_ui`: binary
  exponentiation over the fused squaring and multiplication, with purely real and purely
  imaginary bases reduced to an `Integer` power (times $i^n$ for the latter).
- `Pow<u64>`, `Pow<i64>`, and the matching `PowAssign`s for `GaussianRational`, structured like
  the `GaussianInteger` version; a negative exponent takes the reciprocal, and zero to a negative
  power panics, as for `Rational`.
- `ContentAndPrimitivePart`, `Content`, and `PrimitivePart` traits in `malachite-base`, for
  elements of vector spaces over the rationals with a distinguished integer lattice, implemented
  for `GaussianInteger` (content a `Natural`, the GCD of the parts) and `GaussianRational` (content
  a `Rational`, primitive part a `GaussianInteger` with coprime parts). `GaussianRational`'s power
  is computed through the split, so the intermediate values carry no denominators and there is one
  rational reduction per part at the end instead of several per squaring.
- `CheckedSqrt` for `GaussianInteger`, returning the principal square root (positive real part,
  or zero real part and non-negative imaginary part) of a perfect square and `None` otherwise. The
  root is read off the norm: $N = \sqrt{a^2 + b^2}$, then $x = \sqrt{(N + a) / 2}$ and
  $y = \pm \sqrt{(N - a) / 2}$ with the sign of $b$. `GaussianInteger::checked_sqrts` returns
  all the roots as a `Vec`: none, one for zero, or the principal root and its negative, in the
  canonical order of `ComparableGaussianInteger` (lexicographic by real part, then imaginary).
- `CheckedSqrt` and `checked_sqrts` for `GaussianRational` too, by clearing denominators: with
  $L$ the LCM of the denominators and $S = Lz$, $z$ is a square exactly when the Gaussian
  integer $SL$ is, and $\sqrt{z} = \sqrt{SL} / L$.
- `CheckedRoot<u64>` and `checked_roots` for `GaussianInteger`. A nonzero Gaussian integer has
  either no $n$th roots or exactly $\gcd(n, 4)$ of them; the principal one has argument in
  $(-\pi/g, \pi/g]$ for $g = \gcd(n, 4)$, which is the unique root for odd $n$, the
  `checked_sqrt` convention for $n \equiv 2 \pmod 4$, and the canonical unit form for
  $4 \mid n$. The odd part of the exponent is handled exactly through the norm and a Gaussian
  GCD, and the power of 2 by iterated square roots; no floating point is involved.
- `CheckedRoot<u64>` and `checked_roots` for `GaussianRational`, by clearing denominators: with
  $L$ the LCM of the denominators and $S = Lz$, any root $w$ has $Lw$ integral, so $Lw$ is the
  Gaussian integer root of $S L^{n-1}$.
- `ComparableGaussianInteger` and `ComparableGaussianIntegerRef`, wrappers around
  `GaussianInteger` (by value and by reference) that implement `Ord`, comparing
  lexicographically: first by real part, then by imaginary part. Since no total order on the
  complex numbers is compatible with arithmetic, `GaussianInteger` itself does not implement
  `Ord`; the wrappers provide a canonical order for sorting and for use as `BTreeMap` and
  `BTreeSet` keys, in the spirit of malachite-float's `ComparableFloat` and
  `ComparableFloatRef`.
- Conversions between `GaussianInteger` and the real types, completing the conversion matrix:
  `TryFrom` and `ConvertibleFrom` implementations for `Integer` (succeeding when the value is
  real), `Natural` (real and non-negative), all primitive integers (real and representable),
  and all primitive floats (real and exactly representable), plus `TryFrom` and
  `ConvertibleFrom` from primitive floats (finite integers), mirroring the corresponding
  `Rational` conversion families.

### malachite-q

- A new `GaussianRational` type, parallel to `GaussianInteger`: public `Rational` fields `real`
  and `imaginary`, always valid, with the same surface — constants, `Display` and `FromStr`
  (imaginary terms attach `i` to the numerator, as in `"i/2"` and `"2/3-5i/6"`), `From`
  conversions from every type that converts to `Rational` and componentwise conversions from
  `GaussianInteger`, a blanket `ImaginaryFrom`, serde support,
  and the full exhaustive/random/striped generator set with demo, benchmark, and property-test
  plumbing. `GaussianRational` also implements `IsInteger`, `IsGaussianInteger`, and `IsReal`
  (and `Named`), and `Rational` implements the two new traits.
- `ComparableGaussianRational` and `ComparableGaussianRationalRef`, wrappers around
  `GaussianRational` that implement `Ord` lexicographically (real part first, then imaginary
  part), mirroring malachite-nz's `ComparableGaussianInteger` wrappers: a canonical order for
  sorting and for `BTreeMap`/`BTreeSet` keys.
- Conversions between `GaussianRational` and the real types, completing the conversion matrix:
  `TryFrom` and `ConvertibleFrom` implementations for `Rational` (succeeding when the value is
  real), `GaussianInteger` (both parts integers), `Integer` (a real integer), `Natural` (a real
  non-negative integer), all primitive integers (real and representable), and all primitive
  floats (real and exactly representable), plus `TryFrom` and `ConvertibleFrom` from primitive
  floats (finite values) and from `GaussianInteger` (componentwise, added earlier in this
  cycle). `Rational` also gets `TryFrom` and `ConvertibleFrom` from `GaussianInteger`.

### malachite-float

- `Float` implements the new `IsGaussianInteger` and `IsReal` traits; a `Float` is real unless
  it is `NaN` or infinite.
- The first trigonometric function: `Cos` and `CosAssign` (new traits in malachite-base) for
  `Float`, with the usual `cos_prec_round`, `cos_prec`, `cos_round`, and `_ref`/`_assign`
  variants. Arguments of magnitude 4 or more are reduced modulo $2\pi$, so the cost grows with
  the input's exponent as well as with the precision. Inputs extremely close to an odd multiple
  of $\pi/2$ take a dedicated path that computes the distance to that multiple exactly, so the
  result is correct, and underflows correctly, even when the input agrees with the multiple to
  more than $2^{30}$ bits (a regime MPFR's wider exponent range never reaches).
- `Sin` and `SinAssign` (new traits in malachite-base) for `Float`, with the usual
  `sin_prec_round`, `sin_prec`, `sin_round`, and `_ref`/`_assign` variants: a port of `mpfr_sin`,
  which derives the sine from the cosine as $\pm\sqrt{1-\cos^2 x}$ after reducing arguments of
  magnitude 2 or more modulo $2\pi$. Inputs extremely close to a nonzero multiple of $\pi$ share
  the cosine's exact near-zero path, so the result is correct, and underflows correctly, even
  when the input agrees with the multiple to more than $2^{30}$ bits; the path is also taken as
  soon as the argument reduction detects such an input, where MPFR keeps raising its working
  precision instead.
- `sin_rational_prec_round` and `sin_rational_prec` (with `_ref` variants), the sine of a
  `Rational` as a `Float`, alongside the cosine versions. Small inputs are handled by the sine
  series in exact `Rational` arithmetic, so inputs too small to be `Float`s underflow correctly.
- `sin_with_period_prec_round`, `sin_with_period_prec`, and `sin_with_period_round` (with `_ref`
  and `_assign` variants), a port of `mpfr_sinu`: the sine of a `Float` measured in $u$ths of a
  turn. Multiples of a quarter of a turn are exact (a multiple of a half turn is a zero with the
  sign of the input, as IEEE 754-2019's `sinPi` specifies), as are the twelfths whose sine is
  $\pm1/2$, and thirds, sixths, eighths, and twentieths of a turn are computed from a single
  correctly rounded constant ($\sqrt3$, $\sqrt2$, or $\varphi$). Inputs within $2^{-2^{30}}$ of a
  half turn underflow correctly. `sin_with_period_rational_prec_round` and
  `sin_with_period_rational_prec` (with `_ref` variants) take a `Rational` instead, reaching the
  exact and closed-form cases directly, such as a twelfth or a twentieth of a turn.
  `primitive_float_sin_with_period` and `primitive_float_sin_with_period_rational` give the
  correctly rounded `f32` or `f64` results.
- `sin_pi_prec_round`, `sin_pi_prec`, and `sin_pi_round` (with `_ref` and `_assign` variants),
  `sin_pi_rational_prec_round` and `sin_pi_rational_prec` (with `_ref` variants), and
  `primitive_float_sin_pi` and `primitive_float_sin_pi_rational`: a port of `mpfr_sinpi`, the
  sine in half-turns, delegating to the `sin_with_period` family with a period of 2.
- `SinCos` and `SinCosAssign` (new traits in malachite-base) for `Float`, with the usual
  `sin_cos_prec_round`, `sin_cos_prec`, `sin_cos_round`, and `_ref`/`_assign` variants: a port of
  `mpfr_sin_cos`, computing the sine and cosine together with one argument reduction. The two
  results and their two ternary `Ordering`s are returned as a 4-tuple, and the `_assign` variants
  write the cosine to a second `&mut Float`. Inputs extremely close to a zero of either function
  take that function's exact near-zero path, so the results are correct, and underflow correctly,
  even when the input agrees with the zero to more than $2^{30}$ bits.
  `sin_cos_rational_prec_round` and `sin_cos_rational_prec` (with `_ref` variants) take a
  `Rational` instead, sharing the input rounding and, for inputs too large to be `Float`s, the
  reduction modulo $2\pi$ that dominates their cost. `primitive_float_sin_cos` and
  `primitive_float_sin_cos_rational` give the correctly rounded `f32` or `f64` pairs.
- `sin_cos_with_period_prec_round`, `sin_cos_with_period_prec`, and `sin_cos_with_period_round`
  (with `_ref` and `_assign` variants): the sine and cosine of a `Float` measured in $u$ths of a
  turn, together, with one argument reduction, one computation of $2\pi x/u$, and one `sin_cos`
  per iteration. MPFR has no such function. The results are those of the `sin_with_period` and
  `cos_with_period` families, including the exact quarter turns, the closed-form twelfths, sixths,
  and eighths, and the near-zero paths, so inputs within $2^{-2^{30}}$ of a multiple of a quarter
  turn underflow correctly. `sin_cos_with_period_rational_prec_round` and
  `sin_cos_with_period_rational_prec` (with `_ref` variants) take a `Rational` instead, and
  `primitive_float_sin_cos_with_period` and `primitive_float_sin_cos_with_period_rational` give
  the correctly rounded `f32` or `f64` pairs. `sin_cos_pi_prec_round`, `sin_cos_pi_prec`, and
  `sin_cos_pi_round` (with `_ref` and `_assign` variants), `sin_cos_pi_rational_prec_round` and
  `sin_cos_pi_rational_prec` (with `_ref` variants), and `primitive_float_sin_cos_pi` and
  `primitive_float_sin_cos_pi_rational` are the same in half-turns, delegating with a period of 2.
- `Tan` and `TanAssign` (new traits in malachite-base) for `Float`, with the usual
  `tan_prec_round`, `tan_prec`, `tan_round`, and `_ref`/`_assign` variants: a port of `mpfr_tan`,
  the sine and cosine together and their quotient in one Ziv loop. Unlike MPFR's, the result can
  overflow (an input within $2^{-2^{30}}$ of an odd multiple of $\pi/2$) or underflow (within that
  distance of a multiple of $\pi$); both are decided from exact brackets. `tan_rational_prec_round`
  and `tan_rational_prec` (with `_ref` variants) take a `Rational` instead, with a direct series
  bracket for tiny inputs, including those below the `Float` exponent range. `primitive_float_tan`
  and `primitive_float_tan_rational` give the correctly rounded `f32` or `f64` tangent.
- `tan_with_period_prec_round`, `tan_with_period_prec`, and `tan_with_period_round` (with `_ref`
  and `_assign` variants), a port of `mpfr_tanu`: the tangent of a `Float` measured in $u$ths of a
  turn. Multiples of a quarter turn are exact: a multiple of a half turn is a zero (reached from
  below, so that the function is odd), and an odd multiple of a quarter turn is a pole, returning
  an infinity; odd multiples of an eighth of a turn are $\pm1$, and thirds, sixths, and twelfths
  of a turn are computed from $\sqrt3$ or $\sqrt3/3$. Inputs within $2^{-2^{30}}$ of a multiple of
  a quarter turn overflow or underflow correctly. `tan_with_period_rational_prec_round` and
  `tan_with_period_rational_prec` (with `_ref` variants) take a `Rational` instead, reaching the
  exact and closed-form cases directly and needing no argument reduction beyond the exact one.
  `primitive_float_tan_with_period` and `primitive_float_tan_with_period_rational` give the
  correctly rounded `f32` or `f64` tangent; a primitive float is never merely close enough to a
  pole to overflow, but a `Rational` can be.
- `Atan` and `AtanAssign` (new traits in malachite-base) for `Float`, with the usual
  `atan_prec_round`, `atan_prec`, `atan_round`, and `_ref`/`_assign` variants: a port of
  `mpfr_atan`, the first of the inverse trigonometric functions. $\pm0.0$ gives $\pm0.0$, the only
  exact case, and $\pm\infty$ gives $\pm\pi/2$; the arctangent is odd and bounded, so it never
  overflows. `atan_with_period_prec_round`, `atan_with_period_prec`, `atan_with_period_round`, and
  `atan_with_period` (with `_ref` and `_assign` variants) are a port of `mpfr_atanu`, measuring it
  in $u$ths of a turn as $\arctan(x)u/(2\pi)$ — the inverse of the convention `sin_with_period`
  uses for its input — where an infinite input gives a quarter turn, $\pm1$ an eighth, and a zero
  input or a zero period a zero with the sign of $x$; those are the only exact cases, and the
  result underflows for a tiny $x$ with a small $u$. `atan_pi_prec_round`, `atan_pi_prec`,
  `atan_pi_round`, and `atan_pi` (with the usual variants) are that with $u = 2$: IEEE 754's
  `atanPi`, whose exact cases hold at every precision. Each of the three has `_rational` variants
  taking a `Rational`, which MPFR has no equivalent of, and `primitive_float_*` variants giving
  correctly rounded `f32` and `f64` results.
- `Atan2` and `Atan2Assign` (new traits in malachite-base) for `Float`, with the usual
  `atan2_prec_round`, `atan2_prec`, `atan2_round`, and `_val_ref`/`_ref_val`/`_ref_ref`/`_assign`
  variants: a port of `mpfr_atan2`, the angle of the point $(x,y)$ measured from the positive
  $x$-axis. The twenty ISO C99 special cases are honored, with the sign of a zero argument choosing
  the quadrant, and the zero results are the only exact ones. `atan2_with_period_prec_round`,
  `atan2_with_period_prec`, and `atan2_with_period_round` are a port of `mpfr_atan2u`, measuring
  the angle in $u$ths of a turn, where the axes and the quadrant diagonals are exact;
  `atan2_pi_prec_round`, `atan2_pi_prec`, and `atan2_pi_round` are that with $u = 2$, IEEE 754's
  `atan2Pi` and a port of `mpfr_atan2pi`. The result underflows for a positive $x$ with a tiny
  $|y/x|$. Two deliberate divergences from MPFR: when $u$ is zero this returns a zero with the sign
  of $y$ throughout, where `mpfr_atan2u` returns $\pm1$ for a negative $x$, contradicting its own
  definition and its own answers when $y$ is zero or infinite; and a quotient beyond the exponent
  range is answered from the turn fraction it approaches, where MPFR, whose widened range keeps the
  quotient representable, can instead spend an unbounded amount of time separating that fraction
  from the one beside it. With `_rational` and `primitive_float_*` variants throughout.
- `Asin` and `AsinAssign` (new traits in malachite-base) for `Float`, with the usual
  `asin_prec_round`, `asin_prec`, `asin_round`, and `_ref`/`_assign` variants: a port of
  `mpfr_asin`. NaN, either infinity, and any $|x|>1$ give NaN; $\pm0.0$ is exact and $\pm1$ gives
  $\pm\pi/2$. The arcsine can neither overflow nor underflow. `asin_with_period_prec_round`,
  `asin_with_period_prec`, `asin_with_period_round`, and `asin_with_period` (with the usual
  variants) are a port of `mpfr_asinu`, measuring it in $u$ths of a turn, so that $u = 360$ gives
  degrees, where $\pm1$ gives $\pm u/4$ and $\pm1/2$ gives $\pm u/12$ when $u$ is a multiple of 3;
  `asin_pi_prec_round` and friends are a port of `mpfr_asinpi`, that with $u = 2$. One deliberate
  divergence from MPFR: at $u = 0$ `mpfr_asinu` returns $+0$ for every $x$, although its own
  $x = 0$ case keeps the sign so that the function stays odd; Malachite keeps it throughout, as
  `mpfr_atanu` does. The `_rational` variants, which MPFR has no equivalent of, can underflow where
  the `Float` ones cannot, a `Rational` reaching below the exponent range. With `primitive_float_*`
  variants throughout.
- `Acos` and `AcosAssign` (new traits in malachite-base) for `Float`, with the usual
  `acos_prec_round`, `acos_prec`, `acos_round`, and `_ref`/`_assign` variants: a port of
  `mpfr_acos`. NaN, either infinity, and any $|x|>1$ give NaN; $\pm0.0$ gives $\pi/2$, $1$ gives
  $0.0$, and $-1$ gives $\pi$. The zero at $x = 1$ is the only exact case — unlike the arcsine, a
  zero input is not one, $\pi/2$ never being representable — and overflow is not possible, the
  result lying in $[0,\pi]$. `acos_with_period_prec_round`, `acos_with_period_prec`,
  `acos_with_period_round`, and `acos_with_period` (with the usual variants) are a port of
  `mpfr_acosu`, measuring it in $u$ths of a turn, where a zero input gives $u/4$, $1$ gives $0.0$
  following IEEE 754-2019's `acosPi`, $-1$ gives $u/2$, and $\pm1/2$ gives $u/6$ or $u/3$ when $u$
  is a multiple of 3; `acos_pi_prec_round` and friends are a port of `mpfr_acospi`, that with
  $u = 2$. The `_rational` variants can underflow where the `Float` ones cannot, a `Rational` being
  able to lie within $2^{-2^{31}}$ of 1. With `primitive_float_*` variants throughout.
- `Asec` and `AsecAssign` (new traits in malachite-base) for `Float`, with the usual
  `asec_prec_round`, `asec_prec`, `asec_round`, and `_ref`/`_assign` variants. MPFR has no
  arcsecant, nor any of the forms below. NaN and every $|x|<1$, including the zeros, give NaN;
  $\pm\infty$ gives $\pi/2$, the value the secant grows toward; $1$ gives $0.0$, the only exact
  case; and $-1$ gives $\pi$. `asec_with_period_prec_round`, `asec_with_period_prec`,
  `asec_with_period_round`, and `asec_with_period` (with the usual variants) measure it in $u$ths
  of a turn, with the arccosine's exact cases seen through the reciprocal: $\pm\infty$ gives $u/4$,
  $1$ gives $0.0$, $-1$ gives $u/2$, and $\pm2$ give $u/6$ and $u/3$ when $u$ is a multiple of 3.
  `asec_pi_prec_round` and friends are that with $u = 2$, where $\pm2$ are no longer exact, a third
  of a half-turn not being representable. The `_rational` variants can underflow, a `Rational`
  being able to lie within $2^{-2^{31}}$ of 1. With `primitive_float_*` variants throughout.
- `Acsc` and `AcscAssign` (new traits in malachite-base) for `Float`, with the usual
  `acsc_prec_round`, `acsc_prec`, `acsc_round`, and `_ref`/`_assign` variants. MPFR has no
  arccosecant, nor any of the forms below. The arccosecant is odd. NaN and every $|x|<1$, including
  the zeros, give NaN; $\pm\infty$ give $\pm0.0$, the only exact cases; and $\pm1$ give $\pm\pi/2$.
  Neither overflow nor underflow is possible, a `Float`'s bounded exponent keeping $1/|x|$ above
  twice the smallest positive one. `acsc_with_period_prec_round`, `acsc_with_period_prec`,
  `acsc_with_period_round`, and `acsc_with_period` (with the usual variants) measure it in $u$ths
  of a turn, with the arcsine's exact cases seen through the reciprocal: a zero period gives a zero
  with the sign of $x$, $\pm1$ give $\pm u/4$, and $\pm2$ give $\pm u/12$ when $u$ is a multiple of
  3. `acsc_pi_prec_round` and friends are that with $u = 2$, where $\pm2$ are no longer exact, a
  sixth of a half-turn not being representable. Unlike the arccosecant alone, the periodic forms
  underflow, a small $u$ carrying the quotient below the smallest positive `Float`. With
  `_rational` and `primitive_float_*` variants throughout.
- `Acot` and `AcotAssign` (new traits in malachite-base) for `Float`, with the usual
  `acot_prec_round`, `acot_prec`, `acot_round`, and `_ref`/`_assign` variants. MPFR has no
  arccotangent, nor any of the forms below. This is the odd branch,
  $\operatorname{acot} x = \arctan(1/x)$, with range $(-\pi/2,\pi/2]$: the one that makes the
  arcsecant, arccosecant and arccotangent a uniform family of inverses of reciprocal arguments,
  that inverts `cot` on its own signed behaviour ($\cot(\pm0)=\pm\infty$ and so
  $\operatorname{acot}(\pm\infty)=\pm0$), and that Mathematica uses; the continuous branch
  $\pi/2-\arctan x$ with range $(0,\pi)$ is not provided. NaN gives NaN; $\pm\infty$ give $\pm0.0$,
  the only exact cases; $\pm0.0$ give $\pm\pi/2$, the sign choosing the side of the jump; and
  $\pm1$ give $\pm\pi/4$. Neither overflow nor underflow is possible.
  `acot_with_period_prec_round`, `acot_with_period_prec`, `acot_with_period_round`, and
  `acot_with_period` (with the usual variants) measure it in $u$ths of a turn, where a zero period
  gives a zero with the sign of $x$, $\pm0.0$ give $\pm u/4$ — the jump's two sides, which a period
  makes exact — and $\pm1$ give $\pm u/8$. `acot_pi_prec_round` and friends are that with $u = 2$,
  which unlike the arcsecant's and arccosecant's half-turns loses no exact case, a half and a
  quarter each needing one bit. The periodic forms underflow for a large enough $|x|$. A `Rational`
  zero has no sign, so the `_rational` variants give it the positive side. With `primitive_float_*`
  variants throughout.
- `Cot` and `CotAssign` (new traits in malachite-base) for `Float`, with the usual
  `cot_prec_round`, `cot_prec`, `cot_round`, and `_ref`/`_assign` variants: a port of `mpfr_cot`,
  MPFR's generic reciprocal template with the tangent. MPFR's tangent is itself a quotient of a
  sine and a cosine, so the cotangent is taken as $\cos x/\sin x$ directly, which saves the middle
  rounding and treats the two ends of the exponent range alike. Unlike the secant and the cosecant,
  the cotangent is not bounded away from zero, so it both overflows, within $2^{-2^{30}}$ of a
  multiple of $\pi$, and underflows, within $2^{-2^{30}}$ of an odd multiple of $\pi/2$; each end
  is decided from an exact bracket. MPFR's shortcut for a tiny input is kept and is load-bearing:
  there $\cot x$ is $1/x - x/3 + \ldots$, so rounding $1/x$ settles the result, except when $x$ is
  a power of 2 and $1/x$ is exact, where the true value lies one step short of it, toward zero.
  Without it the Ziv loop would face an exactly representable quotient that no working precision
  could certify. `cot(\pm0.0)` is $\pm\infty$, and the function is odd.
  `primitive_float_cot` gives the correctly rounded `f32` or `f64` cotangent, which neither the
  standard library nor `libm` provides; it overflows for a small enough input.
  `cot_rational_prec_round` and `cot_rational_prec` (with `_ref` variants) take a `Rational`
  instead, with a direct bracket for a tiny input, inverting the tangent's own series bracket; that
  also covers inputs below the `Float` exponent range, which no other path could round, and the
  powers of 2, whose reciprocals are exactly representable and which the Ziv loop could therefore
  never certify. `primitive_float_cot_rational` gives the correctly rounded `f32` or `f64`
  cotangent of a `Rational`.
- `cot_with_period_prec_round`, `cot_with_period_prec`, `cot_with_period_round`, and
  `cot_with_period` (with `_ref` and `_assign` variants), the cotangent of a `Float` measured in
  $u$ths of a turn. MPFR has no `cotu`; this is `cot` with the sine and cosine taken in turns, which
  reduces the argument exactly and so reaches the exact and closed-form cases the radian version
  cannot see. These are the tangent's, reciprocated: odd multiples of $1/8$ of a turn give exactly
  $\pm1$, odd multiples of $1/4$ give exactly $\pm0.0$, and thirds and sixths give
  $\pm\sqrt3/3$ while twelfths give $\pm\sqrt3$. Multiples of a half turn are the poles, where
  the sine is a zero carrying the sign of $x$ and the cosine is $\pm1$, so the infinity takes the
  sign of $x$ at an even multiple and the opposite at an odd one; keeping that identity is what
  makes the function odd. `primitive_float_cot_with_period` gives the correctly rounded `f32` or
  `f64` cotangent in $u$ths of a turn.
  `cot_with_period_rational_prec_round` and `cot_with_period_rational_prec` (with `_ref` variants)
  take a `Rational` instead, reaching the exact and closed-form cases directly and needing no
  argument reduction beyond the exact one. A `Rational` fraction of a turn can be small enough, or
  close enough to a multiple of a half turn, to overflow, and as close to an odd quarter turn to
  underflow; each end is decided from an exact bracket.
  `primitive_float_cot_with_period_rational` gives the correctly rounded `f32` or `f64` cotangent
  of a `Rational` fraction of a turn.
- `cot_pi_prec_round`, `cot_pi_prec`, `cot_pi_round`, and `cot_pi` (with `_ref` and `_assign`
  variants), the cotangent of a `Float` measured in half-turns, delegating to `cot_with_period`
  with a period of 2; MPFR has no `cotpi` to match its `sinpi` and `cospi`. Integers are poles and
  give $\pm\infty$, with the sign of $x$ at an even integer and the opposite at an odd one;
  half-integers give $\pm0.0$, odd multiples of $1/4$ give $\pm1$, odd multiples of $1/6$ give
  $\pm\sqrt3$, and multiples of $1/3$ that are not integers give $\pm\sqrt3/3$.
  `cot_pi_rational_prec_round` and `cot_pi_rational_prec` (with `_ref` variants) take a `Rational`
  instead, and `primitive_float_cot_pi` and `primitive_float_cot_pi_rational` give the correctly
  rounded `f32` or `f64` cotangent.
- `Csc` and `CscAssign` (new traits in malachite-base) for `Float`, with the usual
  `csc_prec_round`, `csc_prec`, `csc_round`, and `_ref`/`_assign` variants: a port of `mpfr_csc`,
  MPFR's generic reciprocal template with the sine. The cosecant never underflows, since its
  magnitude is at least 1, but unlike MPFR's it can overflow: within $2^{-2^{30}}$ of a multiple of
  $\pi$, and for any input whose reciprocal alone leaves the range. MPFR's shortcut for a tiny
  input is kept, where $\csc x$ is $1/x + x/6 + \ldots$ and rounding $1/x$ settles the result
  except when $x$ is a power of 2; without it the Ziv loop could never certify an exactly
  representable reciprocal. `csc(\pm0.0)` is $\pm\infty$, and the function is odd.
  `primitive_float_csc` gives the correctly rounded `f32` or `f64` cosecant, which overflows for a
  small enough input.
  `csc_rational_prec_round` and `csc_rational_prec` (with `_ref` variants) take a `Rational`
  instead, with a direct bracket for a tiny input, inverting a bracket on the sine; that also
  covers inputs below the `Float` exponent range, which no other path could round.
  `primitive_float_csc_rational` gives the correctly rounded `f32` or `f64` cosecant of a
  `Rational`.
- `csc_with_period_prec_round`, `csc_with_period_prec`, `csc_with_period_round`, and
  `csc_with_period` (with `_ref` and `_assign` variants), the cosecant of a `Float` measured in
  $u$ths of a turn. MPFR has no `cscu`; this is `csc` with the sine taken in turns, which reduces
  the argument exactly and so reaches the exact and closed-form cases the radian version cannot
  see: odd quarter turns give $\pm1$, odd twelfths give $\pm2$, eighths give $\pm\sqrt2$, thirds
  and sixths give $\pm2\sqrt3/3$, and twentieths give $\pm2\varphi$ or $\pm2(\varphi-1)$, where
  $\varphi$ is the golden ratio. Multiples of a half turn are poles, where the sine is a zero
  carrying the sign of the input and the cosecant is its reciprocal, an infinity with that sign;
  keeping that identity is what makes the function odd everywhere, at the cost of period $u$ at a
  pole alone. Unlike the secant's, this cosecant can overflow away from a pole, since a tiny angle
  has a huge cosecant; such a result is decided from an exact bracket on the sine.
  `primitive_float_csc_with_period` gives the correctly rounded `f32` or `f64` cosecant in $u$ths
  of a turn, which does overflow for a small enough angle.
  `csc_with_period_rational_prec_round` and `csc_with_period_rational_prec` (with `_ref` variants)
  take a `Rational` instead, reaching the exact and closed-form cases directly and needing no
  argument reduction beyond the exact one. The radian version's shortcut for a tiny input has no
  counterpart here: in turns the angle is never a `Float`, so by Niven's theorem the sine past the
  closed-form cases is irrational and its reciprocal is never exactly representable, which is what
  stalls the radian loop. A `Rational` fraction of a turn can be small enough, or close enough to a
  multiple of a half turn, that the sine falls below the `Float` exponent range; the bracket reads
  that as the overflow it is. `primitive_float_csc_with_period_rational` gives the correctly
  rounded `f32` or `f64` cosecant of a `Rational` fraction of a turn.
- `csc_pi_prec_round`, `csc_pi_prec`, `csc_pi_round`, and `csc_pi` (with `_ref` and `_assign`
  variants), the cosecant of a `Float` measured in half-turns, delegating to `csc_with_period` with
  a period of 2; MPFR has no `cscpi` to match its `sinpi` and `cospi`. Integers are poles and give
  $\pm\infty$ with the sign of $x$, half-integers give $\pm1$, odd multiples of $1/6$ give
  $\pm2$, odd multiples of $1/4$ give $\pm\sqrt2$, and multiples of $1/3$ that are not integers
  give $\pm2\sqrt3/3$. `csc_pi_rational_prec_round` and `csc_pi_rational_prec` (with `_ref`
  variants) take a `Rational` instead, and `primitive_float_csc_pi` and
  `primitive_float_csc_pi_rational` give the correctly rounded `f32` or `f64` cosecant.
- `Sec` and `SecAssign` (new traits in malachite-base) for `Float`, with the usual
  `sec_prec_round`, `sec_prec`, `sec_round`, and `_ref`/`_assign` variants: a port of `mpfr_sec`,
  which instantiates MPFR's generic reciprocal template with the cosine. The secant never
  underflows, since its magnitude is at least 1, but unlike MPFR's it can overflow, for an input
  within $2^{-2^{30}}$ of an odd multiple of $\pi/2$; such a result is decided from an exact
  bracket on the cosine. `primitive_float_sec` gives the correctly rounded `f32` or `f64` secant,
  which neither the standard library nor `libm` provides.
  `sec_rational_prec_round` and `sec_rational_prec` (with `_ref` variants) take a `Rational`
  instead, with a direct series bracket for a tiny input: there the cosine rounds toward zero to
  the `Float` just below 1, whose reciprocal ties back to 1 at every working precision, so the Ziv
  loop would not terminate without it. `primitive_float_sec_rational` gives the correctly rounded
  `f32` or `f64` secant of a `Rational`.
- `sec_with_period_prec_round`, `sec_with_period_prec`, `sec_with_period_round`, and
  `sec_with_period` (with `_ref` and `_assign` variants), the secant of a `Float` measured in $u$ths
  of a turn. MPFR has no `secu`; this is `sec` with the cosine taken in turns, which reduces the
  argument exactly and so reaches the exact and closed-form cases the radian version cannot see:
  even multiples of a half turn give $1$ and odd ones $-1$, thirds and sixths give $\pm2$, eighths
  give $\pm\sqrt2$, twelfths give $\pm2\sqrt3/3$, and fifths and tenths give $\pm2\varphi$ or
  $\pm2(\varphi-1)$, where $\varphi$ is the golden ratio. Odd multiples of a quarter turn are poles,
  where the cosine is $+0.0$ and the secant is its reciprocal, $\infty$; keeping that identity is
  what makes the function even everywhere. `primitive_float_sec_with_period` gives the correctly
  rounded `f32` or `f64` secant in $u$ths of a turn; like the tangent's, it can only reach an
  infinity at an exact pole, never through overflow.
  `sec_with_period_rational_prec_round` and `sec_with_period_rational_prec` (with `_ref` variants)
  take a `Rational` instead, reaching the exact and closed-form cases directly and needing no
  argument reduction beyond the exact one. `primitive_float_sec_with_period_rational` gives the
  correctly rounded `f32` or `f64` secant of a `Rational` fraction of a turn.
- `sec_pi_prec_round`, `sec_pi_prec`, `sec_pi_round`, and `sec_pi` (with `_ref` and `_assign`
  variants), the secant of a `Float` measured in half-turns, delegating to `sec_with_period` with a
  period of 2; MPFR has no `secpi` to match its `sinpi` and `cospi`. Even integers give $1$ and odd
  ones $-1$, half-integers are poles and give $\infty$, odd multiples of $1/4$ give $\pm\sqrt2$,
  and multiples of $1/3$ give $\pm2$. `sec_pi_rational_prec_round` and `sec_pi_rational_prec` (with
  `_ref` variants) take a `Rational` instead, and `primitive_float_sec_pi` and
  `primitive_float_sec_pi_rational` give the correctly rounded `f32` or `f64` secant.
- `tan_pi_prec_round`, `tan_pi_prec`, `tan_pi_round`, and `tan_pi` (with `_ref` and `_assign`
  variants), a port of `mpfr_tanpi`: the tangent of a `Float` measured in half-turns, delegating to
  `tan_with_period` with a period of 2. Integers give a signed zero, half-integers are poles and
  give an infinity, odd multiples of a quarter give $\pm1$, and thirds and sixths give $\pm\sqrt3$
  or $\pm\sqrt3/3$. `tan_pi_rational_prec_round` and `tan_pi_rational_prec` (with `_ref` variants)
  take a `Rational` instead, and `primitive_float_tan_pi` and `primitive_float_tan_pi_rational`
  give the correctly rounded `f32` or `f64` tangent.
- `sin_with_period`, `cos_with_period`, `tan_with_period`, `sin_cos_with_period`, `sin_pi`,
  `cos_pi`, and `sin_cos_pi` on `Float` (each with `_ref` and `_assign` variants), rounding to the
  precision of the input and to the nearest `Float`. This is the tier that `sin`, `cos`, `tan`, and
  `sin_cos` already had through their traits; a function that takes a period cannot go through one,
  since `Sin` and its siblings take no extra argument, so these are inherent methods.
- The Dottie number, the fixed point of the cosine, as `dottie_number_prec_round` and
  `dottie_number_prec` on `Float`, correctly rounded to any precision (Newton's method with a
  certified final bracket), and as a `DottieNumber` trait with constants for primitive floats.
- `sin`, `cos`, and `sin_cos` now use MPFR's asymptotically fast tier (`mpfr_sincos_fast`, binary
  splitting of the Taylor series over chunks of the reduced argument, combined by the angle-addition
  formulas) at and above a tuned precision threshold (25285 bits), as MPFR does at its
  `MPFR_SINCOS_THRESHOLD`, bringing their cost from $O(n^{3/2})$ to $O(n \log^3 n)$ word
  operations up to log factors. The tuner (`-g tune_sincos` in the `malachite-float` binary)
  shares its crossover machinery with `malachite-nz`'s, now in
  `malachite_base::test_util::bench::tune`.
- Fixed `cos_with_period_rational_prec_round` taking a working precision of billions of bits for a
  tiny negative input, and `cos_with_period_prec_round` doing the same for a `Float` just below a
  multiple of its period: the fraction of a turn is now reduced to $[-1/2, 1/2]$, where the
  small-input shortcut applies.
- `primitive_float_sin` and `primitive_float_sin_rational`, the correctly rounded sine of an `f32`
  or `f64`, or of a `Rational` as an `f32` or `f64`.
- `primitive_float_cos` and `primitive_float_cos_rational`, the correctly rounded cosine of an
  `f32` or `f64`, or of a `Rational` as an `f32` or `f64`, alongside the existing
  `primitive_float_exp` and `primitive_float_exp_rational`.
- Fixed `Float` remainders (`rem` and `ieee_remainder` families) by a divisor of more than
  $2^{30}$ bits with an odd mantissa, which overflowed to infinity: the integer remainder was
  rounded to a `Float` before the final shift brought it back into range. `cos` of an argument
  with a near-maximal exponent reduces modulo such a $2\pi$ and was affected.
- `cos_with_period_prec_round`, `cos_with_period_prec`, and `cos_with_period_round` (with `_ref` and `_assign` variants),
  a port of `mpfr_cosu`: the cosine of a `Float` measured in $u$ths of a turn, so that `u = 360`
  is degrees. Multiples of a quarter or a sixth of a turn are exact (an odd quarter turn is
  $+0.0$, as IEEE 754-2019's `cosPi` specifies), and eighths, twelfths, fifths, and tenths of a
  turn are computed from a single correctly rounded constant ($\sqrt2$, $\sqrt3$, or $\varphi$)
  rather than from $\pi$ and a cosine. Inputs within $2^{-2^{30}}$ of an odd quarter turn
  underflow correctly. `cos_with_period_rational_prec_round` and `cos_with_period_rational_prec`
  (with `_ref` variants) take a `Rational` instead, reaching the exact and closed-form cases
  directly, such as a third or an eighth of a turn. `primitive_float_cos_with_period` and
  `primitive_float_cos_with_period_rational` give the correctly rounded `f32` or `f64` results.
- `cos_pi_prec_round`, `cos_pi_prec`, and `cos_pi_round` (with `_ref` and `_assign` variants),
  `cos_pi_rational_prec_round` and `cos_pi_rational_prec` (with `_ref` variants), and
  `primitive_float_cos_pi` and `primitive_float_cos_pi_rational`: a port of `mpfr_cospi`, the
  cosine in half-turns, delegating to the `cos_with_period` family with a period of 2.
- `cos_rational_prec_round` and `cos_rational_prec` (with `_ref` variants), the correctly
  rounded cosine of a `Rational` as a `Float`, alongside the `exp_rational_*` family. Since
  cosine is not monotonic, the result is bracketed by a Lipschitz bound around the cosine of a
  `Float` approximation rather than by bracketing the input, with exact `Rational` handling near
  odd multiples of $\pi/2$ and for inputs too large to be `Float`s.
- Conversions between `Float` and the Gaussian types: `TryFrom` and `ConvertibleFrom`
  implementations converting `GaussianInteger` and `GaussianRational` to `Float` (real and, for
  the rational case, dyadic; minimal precision) and `Float` to either Gaussian type (finite,
  and integral for `GaussianInteger`).

### Documentation

- The `FromStr` docs for `Natural`, `Integer`, and `Rational` now mention the accepted leading
  `'+'` (and, for `Rational`, the `'+'` allowed on the denominator), which the parsers had
  always accepted.

## 0.11.0 — 2026-08-27

The main themes of this release are a large batch of number-theoretic functions (CRT, modular
division and square roots, rational reconstruction, and a family of combinatorial sequences),
broad new MPFR coverage for `Float` (correctly rounded sums, products, and fused operations;
remainders and rounding functions; bit-exact random samplers; and the constants that complete
the MPFR constants section), ten transition-mapping pages on the website documenting how
Malachite corresponds to GMP, MPFR, FLINT, and num, and a substantial upgrade of the num-bigint
compatibility crate.

### Breaking and behavioral changes

- `Float::increment` and `Float::decrement` are now precision-preserving neighbor steps,
  matching IEEE `nextUp`/`nextDown`, MPFR's `mpfr_nextabove`/`nextbelow`, and Rust's
  `f64::next_up`/`next_down`. Previously they were full-ulp steps that could change a value's
  precision at binade boundaries and collapsed precision-1 powers of 2 to zero. If the old
  behavior is needed, write `x ± x.ulp()`.
- Dividing zero by zero now panics, as the documentation always claimed. Previously an
  equal-operands fast path made `Natural`/`Integer` `div_mod`, `div_rem`, and `div_exact` return
  a quotient of 1 when both operands were zero.
- Formatting a negative `Integer` (or a signed primitive through `BaseFmtWrapper`) with the `+`
  flag, a fill/alignment specifier, or a plain width now follows the standard library's rules.
  Previously `{:+}` printed a stray plus after the minus sign and any width forced zero-padding,
  ignoring fill and alignment. Zero-padded forms like `{:08}` are unchanged.
- In malachite-bigint, `Roots for BigInt` now truncates toward zero on negative inputs instead
  of flooring, and `modinv` returns `None` instead of panicking when the value is a multiple of
  the modulus — both matching num-bigint.

### malachite-base

- New arithmetic traits with primitive implementations, also implemented by the bignum types
  where noted below: `Average` (floor and ceiling midpoints, implemented everywhere),
  `Compound`/`CompoundAssign`, `RisingFactorial`, `MulAddMul`/`MulSubMul` (fused
  `x * y ± z * w`), and the comparison family `PartialOrdDouble`/`PartialOrdAbsDouble`/
  `OrdDouble` (compare a number against twice another without computing the double — the shape
  of a round-to-nearest decision).
- New named constants for primitive floats, with corresponding traits: Catalan's constant and
  Euler's constant.
- GMP-style formatting: `gmp_format!` and friends, with `%Z`, `%Q`, and `%R` conversions
  rendering `Integer`, `Rational`, and `Float` values, plus GMP-compatible string conversions
  to back them.
- Balanced-tree folding for iterator `Sum` and `Product` (`balanced_fold`), improving both
  accuracy and speed of long reductions.

### malachite-nz

- Number theory: the Chinese remainder theorem (`multi_crt` and balanced variants), modular
  division (`ModDiv`, `mod_div_list`), modular square roots (`ModSqrt`), Bell numbers (single
  and vector forms), Landau's function, rising factorials, and completed Fibonacci and Lucas
  sequences with improved subfactorials. A Kronecker symbol edge case was also fixed.
- Fused operations: `mul_shr_round` (a fused `(x * y) >> k` with rounding, via a Mulders short
  product) and `MulAddMul`/`MulSubMul` for `Natural` and `Integer`, and `AddMul`/`SubMul` are
  now faster than their unfused equivalents.
- Performance: division and modular arithmetic with precomputed inverses (modular
  multiplication improved by roughly 20% in the precomputed paths) and fused shift-add limb
  kernels.
- Fixed: the 0/0 division contract and negative-number formatting flags listed above, and an
  unsoundness in the `mpfr_can_round_raw` port with 32-bit limbs (a latent bug in MPFR itself
  on 32-bit-limb builds): a carry absorbed by a truncated limb was misread as a binade change,
  letting `Float::can_round` claim an undecidable rounding was decided.

### malachite-q

- `Rational` GCD and extended GCD (in the lattice sense), rational reconstruction (recovering
  p/q from its residue mod m), Dedekind sums, harmonic numbers, and height functions
  (`to_height`, `into_height`, `height_significant_bits`).
- `simplest_rational_in_interval` now uses FLINT's algorithm, and the related
  denominators-in-interval functions were redesigned around a mediant heap, making some of them
  hundreds of times faster.
- `AddMul` and `SubMul` implementations, sequence utilities, and GMP-style string conversions.

### malachite-float

- Correctly rounded aggregates: `Sum`, `Product`, and dot products (ports of `mpfr_sum` and
  `mpfr_dot`, without the latter's abort on extreme exponents), `add_mul`/`sub_mul` (fused
  multiply-add rounded once), `mul_add_mul`/`mul_sub_mul` (`mpfr_fmma`/`fmms`), and
  `Float`-valued factorials.
- More MPFR coverage: `hypot`, `compound` (with an upstream MPFR rounding bug found and
  corrected in the port), `positive_difference` (`mpfr_dim`), `min`/`max`, remainders (`rem`,
  IEEE remainder, and quotient-bit variants), the round-to-integer family including
  `fractional_part` and integer/fraction decomposition, `can_round`, and `subnormalize`
  (enabling faithful emulation of IEEE formats such as quad precision).
- Mixed `Float`/`Rational` variants throughout (fused operations, remainders, `min`/`max`,
  `positive_difference`), treating the `Rational` operand exactly.
- New constants, correctly rounded to any precision: Euler's constant γ (Brent-McMillan),
  Catalan's constant (Adamchik's formula), and the digit-defined Liouville, Champernowne, and
  Copeland-Erdős constants. This completes the MPFR constants section of the mapping.
- Random generation matching MPFR bit for bit: uniform floats in the unit interval and the
  other MPFR samplers, plus a new suite of random and exhaustive `Float` generators for
  testing.
- `ToStringBase` and additional string-conversion functions.
- More correctly rounded `f32`/`f64` functions in the `primitive_float_*` family, computed
  exactly via `Float` and rounded once, including sums, products, and dot products of slices.
- The `increment`/`decrement` semantics change listed above.

### malachite-bigint

- The behavioral fixes for num-bigint parity listed above (`Roots`, `modinv`).
- New optional features matching num-bigint 0.4.8 exactly: `serde` (identical wire format,
  cross-deserializable with num-bigint), `rand` (`RandBigInt`, `RandomBits`,
  `UniformBigInt`/`UniformBigUint`, producing bit-identical value streams from identically
  seeded RNGs), `arbitrary`, and `quickcheck`.
- Completed API surface: `DoubleEndedIterator` for `U32Digits`, `Mul` for `Sign`, and overrides
  of `num_integer::Integer`'s default methods (`div_mod_floor` in one division, `div_ceil`,
  `gcd_lcm`, `extended_gcd_lcm`, `next`/`prev_multiple_of`, `dec`/`inc`), with
  `Euclid`/`CheckedEuclid` forwarded to Malachite's Euclidean-division operations.
- Removed a hex-parsing workaround for a malachite bug that no longer exists.

### Documentation and website

- Ten transition-mapping pages documenting the correspondence between Malachite and other
  libraries, function by function: GMP integers and rationals; FLINT integers, integers mod n,
  rationals, and arithmetic functions; MPFR floats; and num integers, rationals, and traits.
- A documentation audit across the workspace: complexity annotations verified and standardized
  (conventions recorded in `DOC-CONVENTIONS.md`), plus refreshed front-page examples.

## 0.10.0 — 2026-07-26

Reconstructed retroactively. The two big themes were `Float` elementary functions — the
exponential and power families, correctly rounded at any precision — and a complete rewrite of
`Float`-string interconversion.

### Breaking and behavioral changes

- `Float`'s `Display`, `Debug`, and the other string conversions were rewritten on a port of
  MPFR's `get_str`. Output became correctly rounded scientific decimal at every exponent (the
  old implementation bailed out above `|exponent| > 10000`), with MPFR's precision-dependent
  digit counts, so many outputs differ textually from 0.9.2.
- `RationalSequence` in malachite-base was renamed to `FoerSequence` (a sequence that is Finite
  Or Eventually Repeating), freeing the old name from the misreading that it had something to
  do with `Rational`.
- The internal module layouts of malachite-float and malachite-q were reorganized; code that
  named deep module paths directly may have needed import adjustments.

### Highlights

- The `Float` exponential family: `exp`, `exp_x_minus_1`, `power_of_2`, `power_of_10`, and
  their `_x_minus_1` companions, with `Rational`-argument versions and `Float`-valued outputs
  for primitive inputs.
- The `Float` power family: `Float` raised to `Float`, signed and unsigned integer powers, IEEE
  `powr`, and roots — `sqrt`, `cbrt`, and nth roots (`root_u`, `root_s`) — including
  `Float`-valued square roots, cube roots, and logarithms of unsigned integers.
- String-to-`Float` parsing (a port of `set_str`, bases 2 through 62), `to_sci_string`, and
  serde support for `Float`, alongside the `get_str` rewrite above.
- New constants: e, the cube root of 2, Gelfond's constant, the Gelfond-Schneider constant, and
  Ramanujan's constant, with the corresponding primitive-float constant traits in
  malachite-base and the correctly-rounded-`f32`/`f64` emulation machinery
  (`primitive_float_*`) in malachite-float.
- Performance: string conversion with precomputed inverses and a round of division and
  conversion threshold tuning in malachite-nz.

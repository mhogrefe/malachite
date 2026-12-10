# FLINT: `fmpz_factor` and `fmpz_factor_smooth` can return a composite factor after a perfect power

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev, commit `feb6bcc66f4b770fc337719bb2348449044081d1` (2026-11-23):
`fmpz_factor_smooth`, and through it `fmpz_factor` and `fmpz_factor_no_trial`.
**Also affects:** FLINT 3.6.0, `fmpz_factor_smooth` only (see below).
**Found by:** reading `_fmpz_factor_smooth` while porting it to Malachite, 2026-12-10; confirmed
with the program below.

## Summary

When the part of `n` left after trial division is a perfect power whose root `_fmpz_factor_smooth`
does not factor completely, it still returns 1 ("completely factored"). The root's unfactored,
composite part is left in the factor list as if it were prime.

`fmpz_factor_no_trial` trusts that return value, so in 3.7.0-dev `fmpz_factor` returns composite
factors. For `n = 10007 (p q)^2`, with `p` and `q` primes of about 60 bits, it returns
`10007 * (p q)^2`.

## Reproduction

```c
#include <flint/fmpz.h>
#include <flint/fmpz_factor.h>

int main(void)
{
    fmpz_t p, q, n;
    fmpz_factor_t fac;
    fmpz_init(p);
    fmpz_init(q);
    fmpz_init(n);

    /* n = 10007 * (p * q)^2, with p and q primes of about 60 bits */
    fmpz_set_ui(p, UWORD(1152921504606846976));     /* 2^60 */
    fmpz_set_ui(q, UWORD(2305843009213693952));     /* 2^61 */
    fmpz_nextprime(p, p, 1);
    fmpz_nextprime(q, q, 1);
    fmpz_mul(n, p, q);
    fmpz_mul(n, n, n);
    fmpz_mul_ui(n, n, 10007);

    /* look for factors of up to 20 bits */
    fmpz_factor_init(fac);
    int done = fmpz_factor_smooth(fac, n, 20, 1);
    flint_printf("fmpz_factor_smooth returned %d\n", done);
    for (slong i = 0; i < fac->num; i++)
        flint_printf("  %{fmpz}^%wu, prime: %d\n", fac->p + i, fac->exp[i], fmpz_is_prime(fac->p + i));
    fmpz_factor_clear(fac);

    /* complete factorization */
    fmpz_factor_init(fac);
    fmpz_factor(fac, n);
    flint_printf("fmpz_factor:\n");
    for (slong i = 0; i < fac->num; i++)
        flint_printf("  %{fmpz}^%wu, prime: %d\n", fac->p + i, fac->exp[i], fmpz_is_prime(fac->p + i));
    fmpz_factor_clear(fac);

    fmpz_clear(p);
    fmpz_clear(q);
    fmpz_clear(n);
    return 0;
}
```

Output with 3.7.0-dev:

```
fmpz_factor_smooth returned 1
  10007^1, prime: 1
  2658455991569831839194255993715294703^2, prime: 0
fmpz_factor:
  10007^1, prime: 1
  2658455991569831839194255993715294703^2, prime: 0
```

Output with 3.6.0:

```
fmpz_factor_smooth returned 1
  10007^1, prime: 1
  2658455991569831839194255993715294703^2, prime: 0
fmpz_factor:
  10007^1, prime: 1
  2305843009213693967^2, prime: 1
  1152921504606847009^2, prime: 1
```

`fmpz_factor_smooth` should return 0 here, with `(p q)^2` as the unfactored cofactor.

## Cause

In `_fmpz_factor_smooth` (`src/fmpz_factor/factor_smooth.c`), the perfect-power branch is:

```c
exp = fmpz_is_perfect_power(root, n2);

if (exp != 0)
{
    ...
    ret = _fmpz_factor_smooth(fac, root, bits, proved, adaptive);
    fmpz_set_ui(n2, 1);

    _fmpz_factor_concat(factor, fac, exp);
    ...
}
```

and the function ends with

```c
if (ret != 1 && !fmpz_is_one(n2))
   _fmpz_factor_append(factor, n2, 1); /* place cofactor in factor struct */
else
   ret = 1;
```

Since `n2` has just been set to 1, the `else` branch always runs and overwrites the `ret` of the
recursive call with 1. The concatenated list already ends with the root's cofactor, raised to
`exp`, which is exactly what an incomplete result should look like. Only the return value is
wrong.

The trial division in `fmpz_factor` stops after the first 1000 primes when none of them divides
`n`, so it does not remove 10007 (the 1230th prime). `fmpz_factor_no_trial` then finds that `n` is neither prime nor
a perfect power and calls `_fmpz_factor_smooth`. Its trial division by the primes below 2^15
removes 10007 and leaves `(p q)^2`. The recursive call on the root `p q` uses the adaptive bound
`(bits(p q)/3 - 17)`, which is 23, so its ECM search does not find the 60-bit primes, and it
returns 0. The `1` from the outer call then tells `fmpz_factor_no_trial` that the factorization is
complete, and the quadratic sieve is never run on `p q`.

FLINT 3.6.0 has the same branch (`ret = fmpz_factor_smooth(fac, root, bits, proved);`), so its
`fmpz_factor_smooth` is affected in the same way. Its `fmpz_factor` happens to factor this input
correctly, because 3.6.0's `fmpz_factor_no_trial` uses the fixed bound `bits(n)/3 - 17` (69 here)
for the root as well, and ECM then finds `p` and `q`. With primes large enough that ECM fails at
that bound, 3.6.0's `fmpz_factor` should go wrong the same way, though such inputs are slow to
test. The adaptive bound added in 3.7 makes it easy to reach.

## Possible fix

Keep the recursive call's result in the perfect-power branch, for instance:

```c
ret = _fmpz_factor_smooth(fac, root, bits, proved, adaptive);
_fmpz_factor_concat(factor, fac, exp);
...
fmpz_set_ui(n2, 1);
```

and change the final test so it does not overwrite `ret` in that case, e.g. by returning directly
from the branch after freeing what it allocated. When the recursion fails, the last entry of
`factor` is then the root's cofactor (to the power `exp`), which is what `fmpz_factor_no_trial`
expects: it takes the last entry and its exponent as the cofactor and factors it with the
quadratic sieve.

A test could factor `m (p q)^k` for primes `m` among primes 1000 to 3511, `p` and `q` of 50 to 62
bits, and `k` = 2 or 3, and check that every factor `fmpz_factor` returns is prime. It could also
check that `fmpz_factor_smooth(fac, n, 20, 1)` returns 0 for such `n`.

## Malachite side

Malachite's `Factor for Natural` and `Natural::factor_smooth` keep the recursive call's result,
so the first returns `10007 * 2305843009213693967^2 * 1152921504606847009^2` and the second
reports `(p q)^2` as unfactored. The oracle compares Malachite against a fixed copy of FLINT's
front end, `oracle-test/oracle/factor_smooth_fixed.c`, which points to this report.

Minor: the same branch also never clears `root` (`fmpz_init(root)` without `fmpz_clear(root)`).

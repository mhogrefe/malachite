# FLINT: `ecpp_class_poly_genus` inverts unreduced residues, giving wrong factors for small n

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev, commit `feb6bcc66f4b770fc337719bb2348449044081d1` (2026-11-23).
**Not affected:** FLINT 3.6.0, which has no `ecpp` module.
**Found by:** the Malachite oracle (`oracle-test`, mode `ecpp_class_poly_genus`), 2026-11-28.

## Summary

`ecpp_class_poly_genus(F, D, pstar, g, sqrts, ctx)` is supposed to return the factor of the
Hilbert class polynomial over the genus field, reduced modulo the prime `n`: a monic divisor of
`H_D` mod `n`. When `2^(g+1)` or one of the products `den` of the `|p_i^*|` is at least `n`, it
can return a polynomial that does not divide `H_D` mod `n`, or crash.

The prover is not affected, because its `n` are always far larger than `|D|`, and `den <= |D|`.

## Reproduction

```c
#include <stdio.h>
#include <flint/fmpz.h>
#include <flint/fmpz_poly.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/acb_modular.h>
#include <flint/ecpp.h>

/* Does ecpp_class_poly_genus(F, D, ...) mod n divide the Hilbert class polynomial mod n? */
static void check(slong D, const slong * pstar, slong g, const slong * sq, slong n_si)
{
    fmpz_t n;
    fmpz sqrts[4];
    fmpz_mod_ctx_t ctx;
    fmpz_mod_poly_t F, Hn, R;
    fmpz_poly_t H;
    fmpz_init_set_si(n, n_si);
    for (slong i = 0; i < g; i++)
        fmpz_init_set_si(sqrts + i, sq[i]);
    fmpz_mod_ctx_init(ctx, n);
    fmpz_mod_poly_init(F, ctx);
    fmpz_mod_poly_init(Hn, ctx);
    fmpz_mod_poly_init(R, ctx);
    fmpz_poly_init(H);

    int ok = ecpp_class_poly_genus(F, D, pstar, g, sqrts, ctx);
    acb_modular_hilbert_class_poly(H, D);
    fmpz_mod_poly_set_fmpz_poly(Hn, H, ctx);
    fmpz_mod_poly_rem(R, Hn, F, ctx);
    flint_printf("D = %wd, n = %wd: returned %d, deg F = %wd, deg H_D = %wd, F divides H_D mod n: %s\n",
        D, n_si, ok, fmpz_mod_poly_degree(F, ctx), fmpz_poly_degree(H),
        fmpz_mod_poly_is_zero(R, ctx) ? "yes" : "NO");

    fmpz_poly_clear(H);
    fmpz_mod_poly_clear(R, ctx);
    fmpz_mod_poly_clear(Hn, ctx);
    fmpz_mod_poly_clear(F, ctx);
    fmpz_mod_ctx_clear(ctx);
    for (slong i = 0; i < g; i++)
        fmpz_clear(sqrts + i);
    fmpz_clear(n);
}

int main(void)
{
    /* D = -9047 = (-83)(109); -83 = 1 and 109 = 4 = 2^2 mod 7 */
    slong pstar[2] = {-83, 109};
    slong sq7[2] = {1, 2};
    check(-9047, pstar, 2, sq7, 7);
    /* the same D with a prime n > |D|: -83 = 571^2 and 109 = 1277^2 mod 9059 */
    slong sq9059[2] = {571, 1277};
    check(-9047, pstar, 2, sq9059, 9059);
    return 0;
}
```

Output with 3.7.0-dev:

```
D = -9047, n = 7: returned 1, deg F = 44, deg H_D = 88, F divides H_D mod n: NO
D = -9047, n = 9059: returned 1, deg F = 44, deg H_D = 88, F divides H_D mod n: yes
```

The inputs are valid in both cases: `D = (-83)(109)`, `n` is prime with both genus characters 1,
and `sqrts` are square roots of the `p_i^*` modulo `n`.

## Cause

`src/ecpp/genus_poly.c` passes two values to `fmpz_mod_inv` without reducing them modulo `n`:

```c
fmpz_set_ui(inv2, UWORD(1) << (g + 1));
fmpz_mod_inv(inv2, inv2, ctx);            /* line 255 */
...
fmpz_set_si(V, den);
fmpz_mod_inv(V, V, ctx);                  /* line 325 */
```

`fmpz_mod_inv` (`src/fmpz_mod/inv.c`) requires a canonical input, but checks it only with
`FLINT_ASSERT`, which is compiled out of release builds; it then calls `fmpz_gcdinv(d, a, b, n)`,
which assumes `b < n`. With `b >= n` the result is not the inverse. Called directly with `n = 7`,
`fmpz_mod_inv` returns 2951479051793528259 for `b = 8` (its product with 8 is 3 mod 7, not 1) and
-2610923776586582680 for `b = 83`, and it crashes (SIGSEGV) for `b = 109`.

In the example, `den` is 83, 109, or 9047 and `2^(g+1) = 8`, all at least 7.

The FLINT test `t-class_poly_genus` doesn't catch this, since it draws `n` with 60 to 160 bits.

## Possible fix

Reduce before inverting:

```c
fmpz_set_ui(inv2, UWORD(1) << (g + 1));
fmpz_mod_set_fmpz(inv2, inv2, ctx);
fmpz_mod_inv(inv2, inv2, ctx);
...
fmpz_set_si(V, den);
fmpz_mod_set_fmpz(V, V, ctx);
fmpz_mod_inv(V, V, ctx);
```

Both values are then nonzero modulo `n`, since `n` is odd and coprime to `D`.

## Malachite side

Malachite's `class_poly_genus` reduces these values modulo `n` before inverting them, and its
factor divides `H_D` mod `n` for all prime `n`. For `n <= max(|D|, 2^(g+1))` the oracle does not
call FLINT's function; it checks Malachite's result by the defining properties instead (monic, of
degree `h / 2^(g-1)`, and dividing `acb_modular_hilbert_class_poly(D)` mod `n`), with a comment
pointing to this report.

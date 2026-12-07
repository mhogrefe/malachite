/*
    Copyright © 2026 Mikhail Hogrefe

    Uses code adopted from the FLINT Library.

         Copyright © 2026 Fredrik Johansson

    This file is part of Malachite.

    Malachite is free software: you can redistribute it and/or modify it under the terms of the
    GNU Lesser General Public License (LGPL) as published by the Free Software Foundation; either
    version 3 of the License, or (at your option) any later version. See
    <https://www.gnu.org/licenses/>.

    Checks the discriminant search of Malachite's ECPP prover against FLINT's ecpp module. The
    FLINT code is static in ecpp/prove.c, FLINT 3.7.0-dev; lines 53-1126 of that file (the context,
    the tuning, the primorial, the scan state, the shared square roots, the batch of orders, and the
    choice of the next candidate) are copied below verbatim, without the definition of the exported
    ecpp_verbose, and run with one thread.

    - ecpp_tune: `ecpp_tune(bits) = (pmax, hmax, tdivexp)`, compared exactly with _ecpp_tune.
    - ecpp_sqrt_mod_shared: `ecpp_sqrt_mod_shared(a, n) = Some(x)` or `= None`, compared exactly
      with _sqrtmod_shared (with the shared data of scan_init).
    - ecpp_remainder_tree: `ecpp_remainder_tree(x, [m_1, ...]) = [r_1, ...]`, compared exactly with
      x mod m_i.
    - ecpp_scan: `ecpp_scan(n, k) = [(D, m, q), ...]`: the first k candidates of the search for n,
      with the context that ecpp_prove builds for n's size on its first attempt, compared exactly
      with those of _scan_next_candidate (fewer when the pool is exhausted).

    All modes are strict: a nonempty line of any other shape is an error, and so is an input in
    which no line was checked.
*/

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <flint/ulong_extras.h>
#include <flint/fmpz.h>
#include <flint/fmpz_vec.h>
#include <flint/fmpz_mod.h>
#include <flint/fmpz_mod_poly.h>
#include <flint/thread_support.h>
#include <flint/ecpp.h>

#include "oracle.h"

/* ---- FLINT 3.7.0-dev ecpp/prove.c, lines 53-1126 ---- */

#ifdef ECPP_PROFILE
#include <time.h>
static double _now(void)
{
    struct timespec t;
    timespec_get(&t, TIME_UTC);
    return t.tv_sec + 1e-9 * t.tv_nsec;
}
static double prof_scan, prof_hilbert, prof_roots, prof_points;
static double prof_sqrt, prof_corn, prof_split, prof_bpsw;
static slong prof_hsum, prof_nsteps, prof_twists, prof_gain;
static slong prof_nsqrt, prof_ncorn, prof_ncornok, prof_nsplit, prof_nbpsw, prof_nbatch, prof_ndisc;
static slong prof_nobatch, prof_nobatch_tests, prof_fullbatch;
#define PROF_START(v) double v = _now()
#define PROF_ADD(acc, v) acc += _now() - v
#else
#define PROF_START(v)
#define PROF_ADD(acc, v)
#endif

typedef struct
{
    slong D;
    slong h;
    slong o;                            /* degree of the genus factor of H_D */
    double cost;                        /* estimated realisation cost */
    int use_tower;
    slong Dtower;                       /* D or 4D */
    int veven;                          /* v even in 4n = t^2 + |D| v^2 */
    slong g;
    slong pstar[ECPP_DISC_MAXFAC + 1];  /* the p_i^* and q0 */
    fmpz sqrts[ECPP_DISC_MAXFAC + 1];   /* their square roots mod n */
    fmpz_t m;
    fmpz_t q;
}
ecpp_cand_struct;


typedef struct
{
    ecpp_disc_struct * discs;
    slong ndiscs;
    ulong * primes;         /* odd primes up to pmax */
    slong nprimes;
    fmpz primorial[32];     /* product of the primes below 2^i, computed on demand */
    int have_primorial[32];
    fmpz primorial_chunk[32][ECPP_PRIMORIAL_CHUNKS]; /* as a product of chunks of
                               equal size, for a parallel reduction */
    flint_rand_t state;
    slong max_tries;        /* candidates realised per n before giving up */
    slong tdivexp;          /* trial division exponent, fixed from the size of
                               the input for the whole chain (as in CM): the
                               gain per step does not decrease down the
                               chain, and the primorial is computed once */
    /*
        The realisation of a step (class polynomial, root, curve, point)
        is independent of the search for the next step, which only needs
        the cofactor q: with threads it runs on a pool thread while the
        search for q proceeds. At most one realisation is pending; it is
        joined by the next level before that level starts its own.
    */
    struct
    {
        int active;             /* a realisation is pending */
        int threaded;           /* on a pool thread (else already done) */
        slong cert_index;       /* the step's position in the certificate */
        thread_pool_handle handle;
        ecpp_step_struct step;
        ecpp_cand_struct cand;
        fmpz_t n;
        fmpz_mod_ctx_struct * mctx;
        flint_rand_t state;
        int result;
    }
    pending;
    int * results;          /* result of the realisation, per certificate index */
    slong results_alloc;
    int use_threads;        /* threads available and n large enough */
}
ecpp_ctx_struct;



/*
    Size dependent parameters: bits, largest prime of the set, class number
    bound, trial division exponent. The class number bound and the trial
    division exponent follow PARI/GP (with one more bit of trial division
    from 2000 bits on: the batch factoring gets twice as expensive but the
    batches are twice as large and the gain per step grows by a few bits,
    which was measured to pay). The prime set is much smaller than PARI's:
    since only discriminants with many small prime factors have a small
    odd class number part, discriminants with a large prime factor are
    rarely useful, while each such prime costs a square root per step;
    at 4000 bits, primes up to 400 instead of 1400 cut the square roots
    per step from 54 to 29 and the total time by a quarter.
*/
static const slong ecpp_tune[][4] =
{
    {  300,  100,   4, 16 },
    {  400,  120,   5, 17 },
    {  600,  150,   6, 18 },
    {  700,  250,   8, 20 },
    { 1000,  350,  14, 21 },
    { 1200,  400,  16, 21 },
    { 1500,  450,  18, 22 },
    { 2000,  450,  22, 23 },
    { 2500,  500,  26, 24 },
    { 3000,  500,  32, 24 },
    { 3500,  500,  38, 25 },
    { 4000,  500,  44, 25 },
    { 4500,  550,  50, 25 },
    { 5000,  600,  56, 26 },
    { 6000,  700,  68, 27 },
    { 7000,  800,  80, 27 },
    { 8000,  900,  92, 28 },
    { 9000, 1000, 104, 29 },
    {10000, 1100, 116, 30 },
};

static void
_ecpp_tune(slong bits, slong * pmax, slong * hmax, slong * tdivexp)
{
    slong i, n = sizeof(ecpp_tune) / sizeof(ecpp_tune[0]);
    for (i = 0; i < n; i++)
        if (bits <= ecpp_tune[i][0])
            break;
    if (i == n)
    {
        i = n - 1;
        *pmax = ecpp_tune[i][1] + (bits - ecpp_tune[i][0]) * 2 / 5;
        *hmax = ecpp_tune[i][2] + (bits - ecpp_tune[i][0]) / 80;
        *tdivexp = FLINT_MIN(30, ecpp_tune[i][3] + (bits - ecpp_tune[i][0]) / 4000);
    }
    else
    {
        *pmax = ecpp_tune[i][1];
        *hmax = ecpp_tune[i][2];
        *tdivexp = ecpp_tune[i][3];
    }
}



/*
    The product of the primes below 2^e. With threads it is also kept as
    a product of ECPP_PRIMORIAL_CHUNKS chunks of nearly equal size (the
    primes in ranges of equal length), for a parallel reduction; the
    chunks are products of the primes of their range, so that the whole
    costs about one primorial.
*/
static const fmpz *
_ecpp_primorial(ecpp_ctx_struct * ctx, slong e)
{
    if (!ctx->have_primorial[e])
    {
        fmpz_init(ctx->primorial + e);
        if (!ctx->use_threads)
            fmpz_primorial(ctx->primorial + e, UWORD(1) << e);
        else
        {
            slong k, np, alloc = 1024;
            ulong p, B = UWORD(1) << e, lim;
            fmpz * v = _fmpz_vec_init(alloc);
            n_primes_t it;

            n_primes_init(it);
            p = n_primes_next(it);
            fmpz_one(ctx->primorial + e);
            for (k = 0; k < ECPP_PRIMORIAL_CHUNKS; k++)
            {
                lim = (k == ECPP_PRIMORIAL_CHUNKS - 1) ? B : (B / ECPP_PRIMORIAL_CHUNKS) * (k + 1);
                np = 0;
                while (p < lim)
                {
                    if (np == alloc)
                    {
                        slong q;
                        alloc *= 2;
                        v = flint_realloc(v, alloc * sizeof(fmpz));
                        for (q = np; q < alloc; q++)
                            v[q] = 0;
                    }
                    fmpz_set_ui(v + np, p);
                    np++;
                    p = n_primes_next(it);
                }
                fmpz_init(ctx->primorial_chunk[e] + k);
                if (np > 0)
                    _fmpz_vec_prod(ctx->primorial_chunk[e] + k, v, np);
                else
                    fmpz_one(ctx->primorial_chunk[e] + k);
                fmpz_mul(ctx->primorial + e, ctx->primorial + e, ctx->primorial_chunk[e] + k);
            }
            n_primes_clear(it);
            _fmpz_vec_clear(v, alloc);
        }
        ctx->have_primorial[e] = 1;
    }
    return ctx->primorial + e;
}

/* r_k = chunk_k mod prod, in parallel */
typedef struct
{
    const fmpz * chunks;
    const fmpz * prod;
    const fmpz_preinvn_struct * inv;
    fmpz * r;
}
_chunk_args;

static void
_chunk_worker(slong k, void * varg)
{
    _chunk_args * args = (_chunk_args *) varg;
    fmpz_fdiv_r_preinvn(args->r + k, args->chunks + k, args->prod, args->inv);
}

/*
    Per-n state of the discriminant search: genus characters and square
    roots of the p^*, position in the pool, and the current batch of
    cofactors sorted by size with the position of the next one to test.
*/
typedef struct
{
    const fmpz * n;
    const fmpz_mod_ctx_struct * mctx;
    slong bits;
    signed char * sym;      /* (p^* / n): 0 unknown, 1, -1 */
    signed char sym2[3];    /* (-4 / n), (8 / n), (-8 / n) */
    fmpz * sqrt;            /* sqrt(p^*) mod n */
    signed char * have;     /* 0 unknown, 1 known, 2 failed (n composite) */
    fmpz_t sqrt2[3];        /* sqrt(-1), sqrt(2), sqrt(-2) */
    signed char have2[3];
    slong pos;              /* next discriminant of the pool (persevere mode) */
    slong pprime;           /* next prime of the set to consider */
    signed char * active;   /* primes with square root computed (or known non-residues) */
    signed char * used;     /* discriminants already tried for this n */
    slong delta;            /* minimum gain in bits */
    fmpz_t ts_r, ts_g;      /* n - 1 = 2^ts_e ts_r, ts_g = z^ts_r of order 2^ts_e
                               for a non-residue z: shared Tonelli-Shanks data */
    slong ts_e;
    ulong nmodp[4];         /* n mod 5, 7, 11, 13: cheap Kummer descents */
    fmpz_t qmin, qmax, np1;
    /* batch: orders m, cofactors q sorted by size, pool index of D, status
       (0 untested, 1 probable prime not yet used, 2 composite or used) */
    fmpz * bm, * bq;
    slong * bD;
    signed char * bstat;
    signed char * bveven;
    slong nb, balloc, bpos;
    /* q's already tried for this n */
    fmpz * tried;
    slong ntried;
    int composite;
}
ecpp_scan_struct;

static void
scan_init(ecpp_scan_struct * s, const fmpz_t n, const fmpz_mod_ctx_t mctx,
                                                        const ecpp_ctx_struct * ctx)
{
    ulong n8;
    slong i;

    s->n = n;
    s->mctx = mctx;
    s->bits = fmpz_bits(n);
    s->sym = flint_calloc(ctx->nprimes, sizeof(signed char));
    s->sqrt = _fmpz_vec_init(ctx->nprimes);
    s->have = flint_calloc(ctx->nprimes, sizeof(signed char));
    for (i = 0; i < 3; i++)
    {
        fmpz_init(s->sqrt2[i]);
        s->have2[i] = 0;
    }
    n8 = fmpz_fdiv_ui(n, 8);
    s->sym2[0] = (n8 % 4 == 1) ? 1 : -1;            /* (-4 / n) */
    s->sym2[1] = (n8 == 1 || n8 == 7) ? 1 : -1;     /* (8 / n)  */
    s->sym2[2] = (n8 == 1 || n8 == 3) ? 1 : -1;     /* (-8 / n) */
    s->pos = 0;
    s->pprime = 0;
    s->nmodp[0] = fmpz_fdiv_ui(n, 5);
    s->nmodp[1] = fmpz_fdiv_ui(n, 7);
    s->nmodp[2] = fmpz_fdiv_ui(n, 11);
    s->nmodp[3] = fmpz_fdiv_ui(n, 13);
    /* shared Tonelli-Shanks data: one exponentiation per n instead of one
       per square root (and no search for a non-residue per root) */
    fmpz_init(s->ts_r);
    fmpz_init(s->ts_g);
    fmpz_sub_ui(s->ts_r, n, 1);
    s->ts_e = fmpz_val2(s->ts_r);
    fmpz_fdiv_q_2exp(s->ts_r, s->ts_r, s->ts_e);
    {
        ulong z = 2;
        fmpz_t t;
        fmpz_init(t);
        while (1)
        {
            fmpz_set_ui(t, z);
            if (fmpz_jacobi(t, n) == -1)
                break;
            z++;
        }
        fmpz_powm(s->ts_g, t, s->ts_r, n);
        fmpz_clear(t);
    }
    s->active = flint_calloc(ctx->nprimes, sizeof(signed char));
    s->used = flint_calloc(ctx->ndiscs, sizeof(signed char));
    fmpz_init(s->qmin);
    fmpz_init(s->qmax);
    fmpz_init(s->np1);
    /* q must exceed (n^{1/4} + 1)^2; qmin = (floor(n^{1/4}) + 2)^2 suffices */
    fmpz_root(s->qmin, n, 4);
    fmpz_add_ui(s->qmin, s->qmin, 2);
    fmpz_mul(s->qmin, s->qmin, s->qmin);
    /* minimum gain: half the bits removed on average by the trial
       division (Franke, Kleinjung, Morain, Wirth), for large n */
    s->delta = (s->bits >= 1000) ? ctx->tdivexp / 2 + 1 : 1;
    fmpz_fdiv_q_2exp(s->qmax, n, s->delta);
    fmpz_add_ui(s->np1, n, 1);
    s->balloc = 64;
    s->bm = _fmpz_vec_init(s->balloc);
    s->bq = _fmpz_vec_init(s->balloc);
    s->bD = flint_malloc(s->balloc * sizeof(slong));
    s->bstat = flint_malloc(s->balloc * sizeof(signed char));
    s->bveven = flint_malloc(s->balloc * sizeof(signed char));
    s->nb = s->bpos = 0;
    s->tried = _fmpz_vec_init(ctx->max_tries + 2);
    s->ntried = 0;
    s->composite = 0;
}

static void
scan_clear(ecpp_scan_struct * s, const ecpp_ctx_struct * ctx)
{
    slong i;
    flint_free(s->sym);
    _fmpz_vec_clear(s->sqrt, ctx->nprimes);
    flint_free(s->have);
    for (i = 0; i < 3; i++)
        fmpz_clear(s->sqrt2[i]);
    flint_free(s->active);
    flint_free(s->used);
    fmpz_clear(s->ts_r);
    fmpz_clear(s->ts_g);
    fmpz_clear(s->qmin);
    fmpz_clear(s->qmax);
    fmpz_clear(s->np1);
    _fmpz_vec_clear(s->bm, s->balloc);
    _fmpz_vec_clear(s->bq, s->balloc);
    flint_free(s->bD);
    flint_free(s->bstat);
    flint_free(s->bveven);
    _fmpz_vec_clear(s->tried, ctx->max_tries + 2);
}

static void
scan_batch_fit(ecpp_scan_struct * s, slong len)
{
    if (len > s->balloc)
    {
        slong i, old = s->balloc;
        s->balloc = FLINT_MAX(len, 2 * old);
        s->bm = flint_realloc(s->bm, s->balloc * sizeof(fmpz));
        s->bq = flint_realloc(s->bq, s->balloc * sizeof(fmpz));
        s->bD = flint_realloc(s->bD, s->balloc * sizeof(slong));
        s->bstat = flint_realloc(s->bstat, s->balloc * sizeof(signed char));
        s->bveven = flint_realloc(s->bveven, s->balloc * sizeof(signed char));
        for (i = old; i < s->balloc; i++)
            s->bm[i] = s->bq[i] = 0;    /* fresh (uninitialised) memory: cannot use fmpz_zero */
    }
}

/* parallel computation of the missing square roots for a set of discriminants */
typedef struct
{
    ecpp_scan_struct * s;
    const ulong * primes;
    slong * which;      /* prime indices; -1, -2, -3 stand for -1, 2, -2 */
}
_sqrt_args;

/* square root of a (a square) modulo n with the shared Tonelli-Shanks data */
static int
_sqrtmod_shared(fmpz_t x, const fmpz_t a, const ecpp_scan_struct * s)
{
    const fmpz * n = s->n;
    fmpz_t b, g, t, e;
    slong m, r, i;
    int ok = 1;

    fmpz_init(b); fmpz_init(g); fmpz_init(t); fmpz_init(e);
    /* x = a^{(r+1)/2}, b = a^r = x^2 / a */
    fmpz_add_ui(e, s->ts_r, 1);
    fmpz_fdiv_q_2exp(e, e, 1);
    fmpz_powm(x, a, e, n);
    fmpz_mod_mul(b, x, x, s->mctx);
    fmpz_mod_inv(t, a, s->mctx);
    fmpz_mod_mul(b, b, t, s->mctx);
    fmpz_set(g, s->ts_g);
    r = s->ts_e;
    while (!fmpz_is_one(b))
    {
        /* smallest m with b^(2^m) = 1 */
        fmpz_set(t, b);
        for (m = 0; m < r && !fmpz_is_one(t); m++)
            fmpz_mod_mul(t, t, t, s->mctx);
        if (m == r)
        {
            ok = 0;
            break;
        }
        /* t = g^(2^(r-m-1)) */
        fmpz_set(t, g);
        for (i = 0; i < r - m - 1; i++)
            fmpz_mod_mul(t, t, t, s->mctx);
        fmpz_mod_mul(g, t, t, s->mctx);
        fmpz_mod_mul(x, x, t, s->mctx);
        fmpz_mod_mul(b, b, g, s->mctx);
        r = m;
    }
    fmpz_clear(b); fmpz_clear(g); fmpz_clear(t); fmpz_clear(e);
    return ok;
}

static void
_sqrt_worker(slong i, void * varg)
{
    _sqrt_args * args = (_sqrt_args *) varg;
    ecpp_scan_struct * s = args->s;
    slong k = args->which[i];
    fmpz_t t;
    int ok;

    fmpz_init(t);
    if (k < 0)
    {
        if (k == -1) fmpz_sub_ui(t, s->n, 1);
        else if (k == -2) fmpz_set_ui(t, 2);
        else fmpz_sub_ui(t, s->n, 2);
        ok = _sqrtmod_shared(s->sqrt2[-k - 1], t, s);
        s->have2[-k - 1] = ok ? 1 : 2;
    }
    else
    {
        ulong p = args->primes[k];
        if (p % 4 == 1)
            fmpz_set_ui(t, p);
        else
            fmpz_sub_ui(t, s->n, p);
        ok = _sqrtmod_shared(s->sqrt + k, t, s);
        s->have[k] = ok ? 1 : 2;
    }
    fmpz_clear(t);
}

static void
_scan_sqrt_prefetch(ecpp_scan_struct * s, const ecpp_ctx_struct * ctx,
                                                const slong * idx, slong num)
{
    slong i, j, count = 0;
    slong * which = flint_malloc((ctx->nprimes + 3) * sizeof(slong));
    signed char * need = flint_calloc(ctx->nprimes + 3, sizeof(signed char));
    _sqrt_args args;

    for (i = 0; i < num; i++)
    {
        const ecpp_disc_struct * d = ctx->discs + idx[i];
        if (d->q0 == -4) need[ctx->nprimes + 0] = 1;
        if (d->q0 == 8) need[ctx->nprimes + 1] = 1;
        if (d->q0 == -8) need[ctx->nprimes + 2] = 1;
        for (j = 0; j < d->nfac; j++)
            need[d->fac[j]] = 1;
    }
    for (j = 0; j < 3; j++)
        if (need[ctx->nprimes + j] && s->have2[j] == 0)
            which[count++] = -1 - j;
    for (j = 0; j < ctx->nprimes; j++)
        if (need[j] && s->have[j] == 0)
            which[count++] = j;

    args.s = s;
    args.primes = ctx->primes;
    args.which = which;
    if (count == 1 || !ctx->use_threads)
    {
        slong q;
        for (q = 0; q < count; q++)
            _sqrt_worker(q, &args);
    }
    else if (count > 1)
        flint_parallel_do(_sqrt_worker, &args, count, 0, FLINT_PARALLEL_STRIDED);
#ifdef ECPP_PROFILE
    prof_nsqrt += count;
#endif

    flint_free(which);
    flint_free(need);
}

/* sqrt(D) mod n from the cached roots; 0 if some root is missing */
static int
_scan_sqrt_disc(fmpz_t r, const ecpp_scan_struct * s, const ecpp_disc_struct * d)
{
    slong i;

    if (d->q0 == 1)
        fmpz_one(r);
    else
    {
        slong j = (d->q0 == -4) ? 0 : (d->q0 == 8) ? 1 : 2;
        if (s->have2[j] != 1)
            return 0;
        fmpz_mod_add(r, s->sqrt2[j], s->sqrt2[j], s->mctx);
    }
    for (i = 0; i < d->nfac; i++)
    {
        slong k = d->fac[i];
        if (s->have[k] != 1)
            return 0;
        fmpz_mod_mul(r, r, s->sqrt + k, s->mctx);
    }
    return 1;
}

/* Cornacchia and the possible orders for a set of discriminants, in parallel */
typedef struct
{
    ecpp_scan_struct * s;
    const ecpp_ctx_struct * ctx;
    const slong * idx;
    fmpz * m;           /* 6 per discriminant */
    slong * norders;
    signed char * veven;
}
_corn_args;

static void
_corn_worker(slong w, void * varg)
{
    _corn_args * args = (_corn_args *) varg;
    ecpp_scan_struct * s = args->s;
    const ecpp_disc_struct * d = args->ctx->discs + args->idx[w];
    fmpz * ms = args->m + 6 * w;
    fmpz_t sqrtD, t, v, u;
    slong norders = 0;

    fmpz_init(sqrtD); fmpz_init(t); fmpz_init(v); fmpz_init(u);

    /* Malachite's Cornacchia stops its Euclidean loop exactly; see oracle_ecpp_cornacchia. */
    if (_scan_sqrt_disc(sqrtD, s, d) && oracle_ecpp_cornacchia(t, v, s->n, d->D, sqrtD))
    {
        fmpz_add((ms + 0), s->np1, t);
        fmpz_sub((ms + 1), s->np1, t);
        norders = 2;
        if (d->D == -4)
        {
            fmpz_mul_2exp(u, v, 1);
            fmpz_add((ms + 2), s->np1, u);
            fmpz_sub((ms + 3), s->np1, u);
            norders = 4;
        }
        else if (d->D == -3)
        {
            fmpz_mul_ui(u, v, 3);
            fmpz_add((ms + 2), t, u);
            fmpz_fdiv_q_2exp((ms + 2), (ms + 2), 1);
            fmpz_sub((ms + 3), t, u);
            fmpz_fdiv_q_2exp((ms + 3), (ms + 3), 1);
            fmpz_add((ms + 4), s->np1, (ms + 2));
            fmpz_sub((ms + 5), s->np1, (ms + 2));
            fmpz_add((ms + 2), s->np1, (ms + 3));
            fmpz_sub((ms + 3), s->np1, (ms + 3));
            norders = 6;
        }
    }
    args->norders[w] = norders;
    args->veven[w] = (norders > 0) ? fmpz_is_even(v) : 0;

    fmpz_clear(sqrtD); fmpz_clear(t); fmpz_clear(v); fmpz_clear(u);
}

typedef struct
{
    fmpz q;
    fmpz m;
    slong D;
    int veven;
}
_bq_entry;

static int
_bq_cmp(const void * x, const void * y)
{
    return fmpz_cmp(&((const _bq_entry *) x)->q, &((const _bq_entry *) y)->q);
}

/*
    Collects the next batch of orders. As in Enge's CM library (following
    Franke, Kleinjung, Morain and Wirth), the set of primes with a square
    root modulo n is extended, in increasing order and skipping the
    non-residues, until the discriminants of the pool that become
    available (all their odd primes in the set, the character at 2 equal
    to 1, not yet used for this n) are expected to yield about three
    prime cofactors; then square roots (in parallel), Cornacchia for all
    those discriminants (in parallel), removal of the small prime factors
    of the orders with one remainder tree, and the admissible cofactors
    sorted by size. Returns the number of cofactors, 0 when the primes are
    exhausted.
*/
static slong
_scan_fill_batch(ecpp_scan_struct * s, ecpp_ctx_struct * ctx)
{
    slong pmax_tune, hmax, tdivexp, i, j, w;
    slong * idx, * norders;
    fmpz * ms;
    signed char * veven, * mveven;
    _corn_args cargs;
    slong nm = 0, malloc_m = 64, nidx = 0, idx_alloc = 256;
    fmpz * mlist;
    slong * mD;
    double prob_prime, expected;
/* expected prime cofactors per round; the estimate below is optimistic
   (the admissibility of a cofactor is not accounted for): with 3.0 about
   11% of the rounds yield no prime and cost a full batch of tests */
    const double min_prime = ECPP_MIN_PRIME;

    _ecpp_tune(s->bits, &pmax_tune, &hmax, &tdivexp);
    tdivexp = ctx->tdivexp;
    if (s->bits < 1000)
    {
        /* down the chain of a small input, the primorial's size matters:
           the size-tuned bound rather than the input's */
        slong pm2, hm2;
        _ecpp_tune(s->bits, &pm2, &hm2, &tdivexp);
        tdivexp = FLINT_MIN(tdivexp, ctx->tdivexp);
    }
    prob_prime = 1.7811 * tdivexp / (double) s->bits;

    idx = flint_malloc(idx_alloc * sizeof(slong));
    mlist = _fmpz_vec_init(malloc_m);
    mD = flint_malloc(malloc_m * sizeof(slong));
    mveven = flint_malloc(malloc_m * sizeof(signed char));

    s->nb = s->bpos = 0;

    while (nm == 0 && s->pprime < ctx->nprimes)
    {
        slong * newp = flint_malloc(ctx->nprimes * sizeof(slong));
        slong nnew = 0;

        /* extend the prime set until enough is expected */
        expected = 0.0;
        while (expected < min_prime && s->pprime < ctx->nprimes)
        {
            slong k = s->pprime++;
            ulong p = ctx->primes[k];

            if (s->sym[k] == 0)
                s->sym[k] = n_jacobi(fmpz_fdiv_ui(s->n, p), p) == 1 ? 1 : -1;
            if (s->sym[k] != 1)
                continue;
            s->active[k] = 1;
            newp[nnew++] = k;

            /* discriminants that become available with p */
            for (i = 0; i < ctx->ndiscs; i++)
            {
                const ecpp_disc_struct * d = ctx->discs + i;
                int ok = !s->used[i], has = 0;
                if (d->q0 == -4 && s->sym2[0] != 1) ok = 0;
                if (d->q0 == 8 && s->sym2[1] != 1) ok = 0;
                if (d->q0 == -8 && s->sym2[2] != 1) ok = 0;
                for (j = 0; j < d->nfac && ok; j++)
                {
                    if (d->fac[j] == k)
                        has = 1;
                    else if (!s->active[d->fac[j]])
                        ok = 0;
                }
                if (!ok || !has)
                    continue;
                s->used[i] = 1;
                if (nidx == idx_alloc)
                {
                    idx_alloc *= 2;
                    idx = flint_realloc(idx, idx_alloc * sizeof(slong));
                }
                idx[nidx++] = i;
                /* orders per success times the success probability 2^{g-1}/h */
                expected += prob_prime * ((d->D == -3) ? 6.0 : (d->D == -4) ? 4.0 : 2.0) / d->o;
            }
        }
        /* discriminants without odd prime factor (-4, -8) on the first round */
        if (s->pprime <= nnew + 1)
        {
            for (i = 0; i < ctx->ndiscs; i++)
            {
                const ecpp_disc_struct * d = ctx->discs + i;
                if (d->nfac == 0 && !s->used[i])
                {
                    if ((d->q0 == -4 && s->sym2[0] == 1) || (d->q0 == 8 && s->sym2[1] == 1)
                                                        || (d->q0 == -8 && s->sym2[2] == 1))
                    {
                        s->used[i] = 1;
                        idx[nidx++] = i;
                    }
                }
            }
        }
        flint_free(newp);
        if (nidx == 0)
            continue;
#ifdef ECPP_PROFILE
        prof_ndisc += nidx;
#endif

        {
            PROF_START(ta);
            _scan_sqrt_prefetch(s, ctx, idx, nidx);
            PROF_ADD(prof_sqrt, ta);
        }

        norders = flint_malloc(nidx * sizeof(slong));
        ms = _fmpz_vec_init(6 * nidx);
        veven = flint_malloc(nidx * sizeof(signed char));
        {
            PROF_START(tb);
            cargs.s = s; cargs.ctx = ctx; cargs.idx = idx; cargs.m = ms; cargs.norders = norders;
            cargs.veven = veven;
            if (nidx == 1 || !ctx->use_threads)
            {
                for (w = 0; w < nidx; w++)
                    _corn_worker(w, &cargs);
            }
            else
                flint_parallel_do(_corn_worker, &cargs, nidx, 0, FLINT_PARALLEL_STRIDED);
            PROF_ADD(prof_corn, tb);
        }

        for (w = 0; w < nidx; w++)
        {
            for (j = 0; j < norders[w]; j++)
            {
                if (fmpz_sgn(ms + 6 * w + j) <= 0)
                    continue;
                if (nm == malloc_m)
                {
                    malloc_m *= 2;
                    mlist = flint_realloc(mlist, malloc_m * sizeof(fmpz));
                    mD = flint_realloc(mD, malloc_m * sizeof(slong));
                    mveven = flint_realloc(mveven, malloc_m * sizeof(signed char));
                    for (i = nm; i < malloc_m; i++)
                        mlist[i] = 0;
                }
                fmpz_set(mlist + nm, ms + 6 * w + j);
                mD[nm] = idx[w];
                mveven[nm] = veven[w];
                nm++;
            }
        }
        flint_free(norders);
        flint_free(veven);
        _fmpz_vec_clear(ms, 6 * nidx);
        nidx = 0;
    }

    if (nm > 0)
    {
        /* batch removal of the primes below 2^tdivexp: r_i = primorial mod m_i */
        fmpz_multi_mod_t P;
        fmpz * r;
        fmpz_t g, q;
        _bq_entry * ent;
        slong ne = 0;
        PROF_START(tc);

        r = _fmpz_vec_init(nm);
        /* the primorial is huge: reduce it once modulo the product of the
           orders (fmpz_multi_mod_precomp would do this twice), then the
           remainder tree */
        fmpz_multi_mod_init(P);
        fmpz_multi_mod_precompute(P, mlist, nm);
        {
            /* the big division with a precomputed inverse (about three
               times faster than GMP's division at these sizes) */
            fmpz_t prod, r0;
            fmpz_preinvn_t inv;
            fmpz_init(prod);
            fmpz_init(r0);
            _fmpz_vec_prod(prod, mlist, nm);
            fmpz_preinvn_init(inv, prod);
            {
                /* the primorial as a product of chunks: reduced in
                   parallel, then multiplied modulo prod */
                _chunk_args cargs2;
                fmpz * rk = _fmpz_vec_init(ECPP_PRIMORIAL_CHUNKS);
                slong k;
                _ecpp_primorial(ctx, tdivexp);
                cargs2.chunks = ctx->primorial_chunk[tdivexp];
                cargs2.prod = prod;
                cargs2.inv = inv;
                cargs2.r = rk;
                if (ctx->use_threads)
                {
                    flint_parallel_do(_chunk_worker, &cargs2, ECPP_PRIMORIAL_CHUNKS, 0, FLINT_PARALLEL_STRIDED);
                    fmpz_set(r0, rk + 0);
                    for (k = 1; k < ECPP_PRIMORIAL_CHUNKS; k++)
                    {
                        fmpz_mul(r0, r0, rk + k);
                        fmpz_fdiv_r_preinvn(r0, r0, prod, inv);
                    }
                }
                else
                    fmpz_fdiv_r_preinvn(r0, ctx->primorial + tdivexp, prod, inv);
                _fmpz_vec_clear(rk, ECPP_PRIMORIAL_CHUNKS);
            }
            fmpz_preinvn_clear(inv);
            fmpz_multi_mod_precomp(r, P, r0, 0);
            fmpz_clear(prod);
            fmpz_clear(r0);
        }
        fmpz_multi_mod_clear(P);

        fmpz_init(g);
        fmpz_init(q);
        ent = flint_malloc(nm * sizeof(_bq_entry));

        for (i = 0; i < nm; i++)
        {
            fmpz_gcd(g, r + i, mlist + i);
            if (fmpz_is_one(g))
                continue;       /* no small factor at all: unusable */
            fmpz_set(q, mlist + i);
            while (!fmpz_is_one(g))
            {
                fmpz_divexact(q, q, g);
                fmpz_gcd(g, q, g);
            }
            if (fmpz_cmp(q, s->qmin) < 0 || fmpz_cmp(q, s->qmax) > 0)
                continue;
            for (j = 0; j < s->ntried; j++)
                if (fmpz_equal(q, s->tried + j))
                    break;
            if (j < s->ntried)
                continue;
            fmpz_init_set(&ent[ne].q, q);
            fmpz_init_set(&ent[ne].m, mlist + i);
            ent[ne].D = mD[i];
            ent[ne].veven = mveven[i];
            ne++;
        }
        qsort(ent, ne, sizeof(_bq_entry), _bq_cmp);

        scan_batch_fit(s, ne);
        for (i = 0; i < ne; i++)
        {
            fmpz_swap(s->bq + i, &ent[i].q);
            fmpz_swap(s->bm + i, &ent[i].m);
            s->bD[i] = ent[i].D;
            s->bveven[i] = ent[i].veven;
            s->bstat[i] = 0;
            fmpz_clear(&ent[i].q);
            fmpz_clear(&ent[i].m);
        }
        s->nb = ne;
        flint_free(ent);
        _fmpz_vec_clear(r, nm);
        fmpz_clear(g);
        fmpz_clear(q);
        PROF_ADD(prof_split, tc);
#ifdef ECPP_PROFILE
        prof_nsplit += nm; prof_nbatch++;
#endif
    }

    flint_free(idx);
    _fmpz_vec_clear(mlist, malloc_m);
    flint_free(mD);
    flint_free(mveven);

    return s->nb;
}

/* probable primality of a chunk of cofactors, in parallel */
typedef struct
{
    const fmpz * q;
    int * res;
}
_bpsw_args;

static void
_bpsw_worker(slong i, void * varg)
{
    _bpsw_args * args = (_bpsw_args *) varg;
    /* the cofactors have no small prime factors: straight to BPSW */
    args->res[i] = fmpz_is_probabprime_BPSW(args->q + i);
}

/*
    The next candidate (D, m, q) for n: among the probable prime cofactors
    of the current batch (all of which are tested, in parallel, when the
    batch is new), the one with the best estimated cost per bit gained that
    has not been returned yet; when the batch is used up, the next batch.
    Returns 1 and fills c, or 0 if the pool is exhausted.
*/
static int
_scan_next_candidate(ecpp_scan_struct * s, ecpp_ctx_struct * ctx, ecpp_cand_struct * c)
{
    slong nthreads = ctx->use_threads ? flint_get_num_threads() : 1;
    int * res = flint_malloc(nthreads * sizeof(int));
    _bpsw_args args;
    int found = 0;

    /* tests beyond the first probable prime when its degree is not small */
    const slong extra = FLINT_MAX(16, 4 * nthreads);

    while (!found)
    {
        slong i, best = -1;
        double best_score = 0;

        {
            int unused = 0;
            for (i = 0; i < s->bpos; i++)
                if (s->bstat[i] == 1)
                    unused = 1;
            if (s->bpos >= s->nb && !unused)
            {
                /* current batch used up: next one */
                if (s->pprime >= ctx->nprimes)
                {
                    /*
                        The prime set is exhausted without a candidate
                        (an n for which few discriminants are usable, e.g.
                        n = 7 mod 8 excludes all D = -4m, -8m, and no
                        cofactor happened to be prime). Before giving up,
                        run the pool again with every gain accepted: the
                        minimum gain is only a speed heuristic. The square
                        roots are kept.
                    */
                    if (s->delta > 1)
                    {
                        s->delta = 1;
                        fmpz_fdiv_q_2exp(s->qmax, s->n, 1);
                        s->pprime = 0;
                        s->pos = 0;
                        memset(s->active, 0, ctx->nprimes);
                        memset(s->used, 0, ctx->ndiscs);
                        s->nb = s->bpos = 0;
                        continue;
                    }
                    break;
                }
                if (_scan_fill_batch(s, ctx) == 0)
                    continue;
            }
        }

        /*
            Test the untested cofactors, smallest first. The first probable
            prime is the one with the largest gain; testing further only
            pays if a candidate with a much cheaper realisation turns up,
            so stop as soon as one with a cheap realisation has been
            found, and otherwise after a few more tests.
        */
        while (s->bpos < s->nb)
        {
            if (best >= 0 && (ecpp_disc_cost_n(ctx->discs + s->bD[best], s->bveven[best], s->nmodp, s->bits) < 6.0
                                || s->bpos >= best + extra))
                break;
            slong chunk = FLINT_MIN(nthreads, s->nb - s->bpos), b;
            PROF_START(td);

            args.q = s->bq + s->bpos;
            args.res = res;
            if (chunk == 1 || !ctx->use_threads)
            {
                for (b = 0; b < chunk; b++)
                    _bpsw_worker(b, &args);
            }
            else
                flint_parallel_do(_bpsw_worker, &args, chunk, 0, FLINT_PARALLEL_STRIDED);
            PROF_ADD(prof_bpsw, td);
#ifdef ECPP_PROFILE
            prof_nbpsw += chunk;
#endif
            for (b = 0; b < chunk; b++)
            {
                s->bstat[s->bpos + b] = res[b] ? 1 : 2;
                if (res[b] && best == -1)
                    best = s->bpos + b;
            }
            s->bpos += chunk;
        }

#ifdef ECPP_PROFILE
        {
            slong np = 0;
            for (i = 0; i < s->bpos; i++)
                np += (s->bstat[i] == 1);
            if (np == 0 && s->bpos >= s->nb)
                prof_nobatch++, prof_nobatch_tests += s->nb;
            if (s->bpos == s->nb) prof_fullbatch++;
        }
#endif
        best = -1;
        for (i = 0; i < s->bpos; i++)
        {
            if (s->bstat[i] == 1)
            {
                slong gain = FLINT_MAX(1, s->bits - (slong) fmpz_bits(s->bq + i));
                /* realisation cost plus the per-step cost of the scan
                   (square roots, batch factoring, tests), in units of a
                   scalar multiplication, per bit gained */
                double cst = ecpp_disc_cost_n(ctx->discs + s->bD[i], s->bveven[i], s->nmodp, s->bits);
                double score = (cst + 4.0 + s->bits / 500.0) / gain;
                if (cst >= 1e5)
                {
                    s->bstat[i] = 2;    /* never realised (no way to a curve) */
                    continue;
                }
                if (best == -1 || score < best_score)
                {
                    best = i;
                    best_score = score;
                }
            }
        }

        if (best >= 0)
        {
            const ecpp_disc_struct * d = ctx->discs + s->bD[best];
            c->D = d->D;
            c->h = d->h;
            c->o = d->o;
            c->cost = d->cost;
            c->veven = s->bveven[best];
            c->use_tower = ecpp_disc_use_tower(d, c->veven, &c->Dtower);
            c->cost = ecpp_disc_cost_n(d, c->veven, s->nmodp, s->bits);
            c->g = 0;
            for (i = 0; i < d->nfac; i++)
            {
                ulong p = ctx->primes[d->fac[i]];
                c->pstar[c->g] = (p % 4 == 1) ? (slong) p : -(slong) p;
                fmpz_set(c->sqrts + c->g, s->sqrt + d->fac[i]);
                c->g++;
            }
            if (d->q0 != 1)
            {
                slong j = (d->q0 == -4) ? 0 : (d->q0 == 8) ? 1 : 2;
                c->pstar[c->g] = d->q0;
                fmpz_mod_add(c->sqrts + c->g, s->sqrt2[j], s->sqrt2[j], s->mctx);
                c->g++;
            }
            fmpz_set(c->m, s->bm + best);
            fmpz_set(c->q, s->bq + best);
            s->bstat[best] = 2;
            found = 1;
        }
    }

    flint_free(res);
    return found;
}
static long scan_checked = 0;

static void
chomp(char * line)
{
    size_t len = strlen(line);
    while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r'))
    {
        line[--len] = '\0';
    }
}

static int
cut_prefix(char ** line, const char * prefix)
{
    size_t len = strlen(prefix);
    if (strncmp(*line, prefix, len) != 0)
    {
        return 0;
    }
    *line += len;
    return 1;
}

static int
fail_line(const char * mode, int line_number, const char * what, const char * line)
{
    flint_printf("error in %s test, line %d: %s\n  %s\n", mode, line_number, what, line);
    return 1;
}

/* Reads an optionally negative decimal integer at *p into an fmpz, advancing *p. */
static int
read_fmpz_at(fmpz_t x, const char ** p)
{
    const char * q = *p;
    if (*q == '-')
    {
        q++;
    }
    if (*q < '0' || *q > '9')
    {
        return 0;
    }
    while (*q >= '0' && *q <= '9')
    {
        q++;
    }
    size_t l = q - *p;
    char * buf = malloc(l + 1);
    memcpy(buf, *p, l);
    buf[l] = '\0';
    int ok = fmpz_set_str(x, buf, 10) == 0;
    free(buf);
    *p = q;
    return ok;
}

static int
expect(const char ** p, const char * s)
{
    size_t len = strlen(s);
    if (strncmp(*p, s, len) != 0)
    {
        return 0;
    }
    *p += len;
    return 1;
}





/* ---- end of the copy ---- */

/* The context that ecpp_prove builds for n's size on its first attempt (its setup code). */
static void
scan_ctx_init(ecpp_ctx_struct * ctx, slong bits)
{
    slong pmax, hmax, tdivexp, Dmax, i;
    int bigpool;
    n_primes_t iter;
    slong alloc = 64;
    ulong p;
    _ecpp_tune(bits, &pmax, &hmax, &tdivexp);
    ctx->primes = flint_malloc(alloc * sizeof(ulong));
    ctx->nprimes = 0;
    n_primes_init(iter);
    n_primes_next(iter);    /* skip 2 */
    while ((p = n_primes_next(iter)) <= (ulong) pmax)
    {
        if (ctx->nprimes == alloc)
        {
            alloc *= 2;
            ctx->primes = flint_realloc(ctx->primes, alloc * sizeof(ulong));
        }
        ctx->primes[ctx->nprimes++] = p;
    }
    n_primes_clear(iter);
    bigpool = (bits >= ECPP_BIGPOOL_BITS);
    Dmax = bigpool ? (WORD(1) << ECPP_DMAX_BITS(bits))
                   : FLINT_MIN(pmax * pmax, WORD(1) << ECPP_DMAX_BITS(bits));
    Dmax = FLINT_MAX(Dmax, 40000);
    ctx->ndiscs = ecpp_disc_table(&ctx->discs, ctx->primes, ctx->nprimes, Dmax,
                                  FLINT_MIN(4000, ECPP_POOL_HMAX), FLINT_MIN(256, ECPP_POOL_OMAX),
                                  (bigpool ? ECPP_DISC_COST_MAX : 0.0));
    for (i = 0; i < 32; i++)
        ctx->have_primorial[i] = 0;
    ctx->max_tries = 16;
    ctx->tdivexp = tdivexp;
    flint_rand_init(ctx->state);
    ctx->use_threads = 0;
}

static void
scan_ctx_clear(ecpp_ctx_struct * ctx)
{
    slong i;
    for (i = 0; i < 32; i++)
        if (ctx->have_primorial[i])
            fmpz_clear(ctx->primorial + i);
    flint_rand_clear(ctx->state);
    flint_free(ctx->primes);
    flint_free(ctx->discs);
}

static int
check_ecpp_tune_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_tune("))
        return fail_line("ecpp_tune", line_number, "unrecognized line", line);
    fmpz_t b, x, y, z;
    fmpz_init(b); fmpz_init(x); fmpz_init(y); fmpz_init(z);
    const char * q = start;
    int ok = read_fmpz_at(b, &q) && fmpz_fits_si(b) && fmpz_sgn(b) > 0 && expect(&q, ") = (")
        && read_fmpz_at(x, &q) && expect(&q, ", ") && read_fmpz_at(y, &q) && expect(&q, ", ")
        && read_fmpz_at(z, &q) && strcmp(q, ")") == 0;
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_tune", line_number, "unrecognized line", line);
    else
    {
        slong pmax, hmax, tdivexp;
        _ecpp_tune(fmpz_get_si(b), &pmax, &hmax, &tdivexp);
        scan_checked += 1;
        if (fmpz_cmp_si(x, pmax) != 0 || fmpz_cmp_si(y, hmax) != 0 || fmpz_cmp_si(z, tdivexp) != 0)
        {
            flint_printf("error in ecpp_tune test, line %d. FLINT: (%wd, %wd, %wd)\n  %s\n",
                         line_number, pmax, hmax, tdivexp, line);
            result = 1;
        }
    }
    fmpz_clear(b); fmpz_clear(x); fmpz_clear(y); fmpz_clear(z);
    return result;
}

static int
check_ecpp_sqrt_mod_shared_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_sqrt_mod_shared("))
        return fail_line("ecpp_sqrt_mod_shared", line_number, "unrecognized line", line);
    fmpz_t a, n, x, y;
    fmpz_init(a); fmpz_init(n); fmpz_init(x); fmpz_init(y);
    const char * q = start;
    int some = 0;
    int ok = read_fmpz_at(a, &q) && expect(&q, ", ") && read_fmpz_at(n, &q)
        && expect(&q, ") = ") && fmpz_cmp_ui(n, 3) >= 0 && fmpz_is_odd(n)
        && fmpz_sgn(a) > 0 && fmpz_cmp(a, n) < 0;
    if (ok)
    {
        if (strcmp(q, "None") == 0)
            some = 0;
        else
        {
            some = 1;
            ok = expect(&q, "Some(") && read_fmpz_at(x, &q) && strcmp(q, ")") == 0;
        }
    }
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_sqrt_mod_shared", line_number, "unrecognized line", line);
    else
    {
        ecpp_scan_struct s;
        fmpz_mod_ctx_t mctx;
        fmpz_mod_ctx_init(mctx, n);
        s.n = n;
        s.mctx = mctx;
        /* the shared Tonelli-Shanks data, as in scan_init */
        fmpz_init(s.ts_r);
        fmpz_init(s.ts_g);
        fmpz_sub_ui(s.ts_r, n, 1);
        s.ts_e = fmpz_val2(s.ts_r);
        fmpz_fdiv_q_2exp(s.ts_r, s.ts_r, s.ts_e);
        {
            ulong z = 2;
            fmpz_t t;
            fmpz_init(t);
            while (1)
            {
                fmpz_set_ui(t, z);
                if (fmpz_jacobi(t, n) == -1)
                    break;
                z++;
            }
            fmpz_powm(s.ts_g, t, s.ts_r, n);
            fmpz_clear(t);
        }
        int fok = _sqrtmod_shared(y, a, &s);
        scan_checked += 1;
        if (fok != some || (some && !fmpz_equal(x, y)))
        {
            flint_printf("error in ecpp_sqrt_mod_shared test, line %d. FLINT: %d %{fmpz}\n  %s\n",
                         line_number, fok, y, line);
            result = 1;
        }
        fmpz_clear(s.ts_r);
        fmpz_clear(s.ts_g);
        fmpz_mod_ctx_clear(mctx);
    }
    fmpz_clear(a); fmpz_clear(n); fmpz_clear(x); fmpz_clear(y);
    return result;
}

/* Reads `[x, y, ...]` at *p into a growing vector, setting *len. */
static int
read_list_at(fmpz ** xs, slong * len, slong * alloc, const char ** p)
{
    *len = 0;
    if (!expect(p, "["))
        return 0;
    if (expect(p, "]"))
        return 1;
    while (1)
    {
        if (*len == *alloc)
        {
            slong i, old = *alloc;
            *alloc = 2 * old + 4;
            *xs = flint_realloc(*xs, *alloc * sizeof(fmpz));
            for (i = old; i < *alloc; i++)
                fmpz_init(*xs + i);
        }
        if (!read_fmpz_at(*xs + *len, p))
            return 0;
        *len += 1;
        if (expect(p, "]"))
            return 1;
        if (!expect(p, ", "))
            return 0;
    }
}

static int
check_ecpp_remainder_tree_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_remainder_tree("))
        return fail_line("ecpp_remainder_tree", line_number, "unrecognized line", line);
    fmpz_t x, r;
    fmpz_init(x); fmpz_init(r);
    fmpz * ms = NULL, * rs = NULL;
    slong nm = 0, nr = 0, am = 0, ar = 0, i;
    const char * q = start;
    int ok = read_fmpz_at(x, &q) && fmpz_sgn(x) >= 0 && expect(&q, ", ")
        && read_list_at(&ms, &nm, &am, &q) && expect(&q, ") = ")
        && read_list_at(&rs, &nr, &ar, &q) && q[0] == '\0' && nm == nr && nm > 0;
    for (i = 0; ok && i < nm; i++)
        ok = fmpz_sgn(ms + i) > 0;
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_remainder_tree", line_number, "unrecognized line", line);
    else
    {
        scan_checked += 1;
        for (i = 0; i < nm; i++)
        {
            fmpz_mod(r, x, ms + i);
            if (!fmpz_equal(r, rs + i))
            {
                flint_printf("error in ecpp_remainder_tree test, line %d, modulus %wd. "
                             "Expected %{fmpz}\n  %s\n", line_number, i, r, line);
                result = 1;
                break;
            }
        }
    }
    for (i = 0; i < am; i++)
        fmpz_clear(ms + i);
    for (i = 0; i < ar; i++)
        fmpz_clear(rs + i);
    flint_free(ms);
    flint_free(rs);
    fmpz_clear(x); fmpz_clear(r);
    return result;
}

static int
check_ecpp_scan_line(char * line, int line_number)
{
    chomp(line);
    if (line[0] == '\0')
        return 0;
    char * start = line;
    if (!cut_prefix(&start, "ecpp_scan("))
        return fail_line("ecpp_scan", line_number, "unrecognized line", line);
    fmpz_t n, kk;
    fmpz_init(n); fmpz_init(kk);
    slong k = 0, num = 0, i;
    slong ds[64];
    fmpz ms[64], qs[64];
    for (i = 0; i < 64; i++)
    {
        fmpz_init(ms + i);
        fmpz_init(qs + i);
    }
    const char * q = start;
    int ok = read_fmpz_at(n, &q) && fmpz_bits(n) > 64 && fmpz_is_odd(n) && expect(&q, ", ")
        && read_fmpz_at(kk, &q) && fmpz_fits_si(kk) && fmpz_sgn(kk) > 0
        && fmpz_cmp_ui(kk, 64) <= 0 && expect(&q, ") = [");
    if (ok)
    {
        k = fmpz_get_si(kk);
        if (!expect(&q, "]"))
        {
            while (ok)
            {
                fmpz_t d;
                fmpz_init(d);
                ok = num < k && expect(&q, "(") && read_fmpz_at(d, &q) && fmpz_fits_si(d)
                    && expect(&q, ", ") && read_fmpz_at(ms + num, &q) && expect(&q, ", ")
                    && read_fmpz_at(qs + num, &q) && expect(&q, ")");
                if (ok)
                    ds[num++] = fmpz_get_si(d);
                fmpz_clear(d);
                if (!ok || expect(&q, "]"))
                    break;
                ok = expect(&q, ", ");
            }
        }
        ok = ok && q[0] == '\0';
    }
    int result = 0;
    if (!ok)
        result = fail_line("ecpp_scan", line_number, "unrecognized line", line);
    else
    {
        ecpp_ctx_struct ctx;
        ecpp_scan_struct s;
        ecpp_cand_struct c;
        fmpz_mod_ctx_t mctx;
        slong got = 0;
        scan_ctx_init(&ctx, fmpz_bits(n));
        fmpz_mod_ctx_init(mctx, n);
        scan_init(&s, n, mctx, &ctx);
        fmpz_init(c.m);
        fmpz_init(c.q);
        for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
            fmpz_init(c.sqrts + i);
        for (i = 0; i < k && result == 0; i++)
        {
            if (!_scan_next_candidate(&s, &ctx, &c))
                break;
            got++;
            if (i >= num || c.D != ds[i] || !fmpz_equal(c.m, ms + i) || !fmpz_equal(c.q, qs + i))
            {
                flint_printf("error in ecpp_scan test, line %d, candidate %wd. FLINT: (%wd, "
                             "%{fmpz}, %{fmpz})\n  %s\n", line_number, i, c.D, c.m, c.q, line);
                result = 1;
            }
        }
        if (result == 0 && got != num)
        {
            flint_printf("error in ecpp_scan test, line %d: FLINT found %wd candidates\n  %s\n",
                         line_number, got, line);
            result = 1;
        }
        scan_checked += 1;
        fmpz_clear(c.m);
        fmpz_clear(c.q);
        for (i = 0; i <= ECPP_DISC_MAXFAC; i++)
            fmpz_clear(c.sqrts + i);
        scan_clear(&s, &ctx);
        fmpz_mod_ctx_clear(mctx);
        scan_ctx_clear(&ctx);
    }
    for (i = 0; i < 64; i++)
    {
        fmpz_clear(ms + i);
        fmpz_clear(qs + i);
    }
    fmpz_clear(n); fmpz_clear(kk);
    return result;
}

#define SCAN_RUNNER(name, checker) \
    int \
    run_##name(const char * arg) \
    { \
        scan_checked = 0; \
        int result = for_each_line(arg, checker); \
        if (result != 0) \
        { \
            return result; \
        } \
        if (require_some_lines(#name, scan_checked)) \
        { \
            return 1; \
        } \
        flint_printf(#name ": %ld lines\n", scan_checked); \
        return 0; \
    }

SCAN_RUNNER(ecpp_tune, check_ecpp_tune_line)
SCAN_RUNNER(ecpp_sqrt_mod_shared, check_ecpp_sqrt_mod_shared_line)
SCAN_RUNNER(ecpp_remainder_tree, check_ecpp_remainder_tree_line)
SCAN_RUNNER(ecpp_scan, check_ecpp_scan_line)

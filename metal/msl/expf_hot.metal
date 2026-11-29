inline cr_result expf_fast(float x) {
    exp_parts p = exp_reduce(x);
    float q = fma(p.rh, p.rl, p.rh * p.rh * fma(p.rh, fma(p.rh, 0x1.555556p-5f, 0x1.555556p-3f), 0.5f));
    df d = two_prod(p.s.hi, p.rh);
    d.lo = fma(p.s.hi, p.rl + q, fma(p.s.lo, p.rh, d.lo));
    df v = two_sum(p.s.hi, d.hi);
    v = fast_two_sum(v.hi, v.lo + (p.s.lo + d.lo));
    cr_result r = decide(v, fabs(v.hi) * 0x1p-39f);
    return {exp_scale(r.value, p.e), r.hard};
}

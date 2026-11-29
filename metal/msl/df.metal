struct df {
    float hi;
    float lo;
};

inline df df_make(float2 c) {
    return {c.x, c.y};
}

inline df two_sum(float a, float b) {
    float s = a + b;
    float bp = s - a;
    float ap = s - bp;
    return {s, (a - ap) + (b - bp)};
}

inline df fast_two_sum(float a, float b) {
    float s = a + b;
    return {s, b - (s - a)};
}

inline df two_prod(float a, float b) {
    float p = a * b;
    return {p, fma(a, b, -p)};
}

inline df df_neg(df a) {
    return {-a.hi, -a.lo};
}

inline df df_add_f(df a, float b) {
    df s = two_sum(a.hi, b);
    return fast_two_sum(s.hi, s.lo + a.lo);
}

inline df df_add_fast(df a, df b) {
    df s = two_sum(a.hi, b.hi);
    return fast_two_sum(s.hi, s.lo + (a.lo + b.lo));
}

inline df df_add(df a, df b) {
    df s = two_sum(a.hi, b.hi);
    df t = two_sum(a.lo, b.lo);
    s = fast_two_sum(s.hi, s.lo + t.hi);
    return fast_two_sum(s.hi, s.lo + t.lo);
}

inline df df_mul(df a, df b) {
    df p = two_prod(a.hi, b.hi);
    return fast_two_sum(p.hi, fma(a.hi, b.lo, fma(a.lo, b.hi, p.lo)));
}

inline df df_mul_f(df a, float b) {
    df p = two_prod(a.hi, b);
    return fast_two_sum(p.hi, fma(a.lo, b, p.lo));
}

struct cr_result {
    float value;
    bool hard;
};

inline cr_result decide(df r, float err) {
    float ub = r.hi + (r.lo + err);
    float lb = r.hi + (r.lo - err);
    return {ub, ub != lb};
}

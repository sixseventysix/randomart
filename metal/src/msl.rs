pub const HEADER: &str = "#include <metal_stdlib>\nusing namespace metal;\n#pragma clang fp contract(off)\n";

pub const IMPORTS: &str = include_str!("../msl/imports.metal");

pub const DF: &str = include_str!("../msl/df.metal");
pub const TRIG_COMMON: &str = include_str!("../msl/trig_common.metal");
pub const EXP_COMMON: &str = include_str!("../msl/exp_common.metal");

pub const TRIG_TABLES: &str = include_str!("../msl/trig_tables.metal");
pub const TRIG_HOT: &str = include_str!("../msl/trig_hot.metal");
pub const EXPF_HOT: &str = include_str!("../msl/expf_hot.metal");
pub const CR: &str = include_str!("../msl/cr.metal");

pub const TRIG_COLD: &str = include_str!("../msl/trig_cold.metal");
pub const TRIG_FIXED: &str = include_str!("../msl/trig_fixed.metal");
pub const EXPF_COLD: &str = include_str!("../msl/expf_cold.metal");
pub const SINF_HARD: &str = include_str!("../msl/sinf_hard.metal");
pub const COSF_HARD: &str = include_str!("../msl/cosf_hard.metal");
pub const EXPF_HARD: &str = include_str!("../msl/expf_hard.metal");
pub const SLOW: &str = include_str!("../msl/slow.metal");

pub fn hot() -> String {
    [DF, TRIG_COMMON, EXP_COMMON, TRIG_TABLES, TRIG_HOT, EXPF_HOT, CR].concat()
}

pub fn cold() -> String {
    [DF, TRIG_COMMON, EXP_COMMON, TRIG_COLD, TRIG_FIXED, EXPF_COLD, SINF_HARD, COSF_HARD, EXPF_HARD, SLOW].concat()
}

pub fn library() -> String {
    [DF, TRIG_COMMON, EXP_COMMON, TRIG_COLD, TRIG_FIXED, EXPF_COLD, SINF_HARD, COSF_HARD, EXPF_HARD, SLOW, TRIG_TABLES, TRIG_HOT, EXPF_HOT, CR].concat()
}

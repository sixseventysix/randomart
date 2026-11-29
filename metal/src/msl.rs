pub const DF: &str = include_str!("../msl/df.metal");
pub const SIN_TABLES: &str = include_str!("../msl/sin_tables.metal");
pub const SINF: &str = include_str!("../msl/sinf.metal");
pub const SINF_HARD: &str = include_str!("../msl/sinf_hard.metal");
pub const SINF_FIXED: &str = include_str!("../msl/sinf_fixed.metal");
pub const SINF_CR: &str = include_str!("../msl/sinf_cr.metal");

pub fn sinf_library() -> String {
    [DF, SIN_TABLES, SINF, SINF_HARD, SINF_FIXED, SINF_CR].concat()
}

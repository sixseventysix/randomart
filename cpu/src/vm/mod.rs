mod compile;
mod run;

pub use compile::compile;
pub use run::EvaluationStack;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Instruction {
    XOnlySubtree(usize),
    YOnlySubtree(usize),
    Const(f32),
    Sqrt,
    Sin,
    Cos,
    Exp,
    Add,
    Mult,
    Div,
    Mix,
}

pub struct Cache {
    pub x_rows: Vec<Vec<f32>>,
    pub y_values: Vec<Vec<f32>>,
}

pub struct Program {
    instructions: Vec<Instruction>,
    cache: Cache,
}

impl Program {
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    pub fn cache(&self) -> &Cache {
        &self.cache
    }
}

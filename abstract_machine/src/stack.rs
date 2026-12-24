use crate::cell::Cell;



pub struct Stack {
    pub contents: Vec<StackVal>
}

pub enum StackVal {
    CE,
    CP,
    PermCount(usize),
    Var(Cell)
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            contents: Vec::new()
        }
    }
}
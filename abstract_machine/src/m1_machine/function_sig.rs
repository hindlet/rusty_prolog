
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FunctionSig {
    pub instruction_index: usize, // points to the instruction line of this function
    pub arg_count: usize
}
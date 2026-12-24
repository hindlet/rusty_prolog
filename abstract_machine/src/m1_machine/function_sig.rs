
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FunctionSig {
    pub sig_index: usize,
    pub arg_count: usize
}

impl FunctionSig {
    pub fn to_string(&self, sigs: &Vec<String>) -> String{
        format!("{}/{}", sigs[self.sig_index], self.arg_count)
    }
}
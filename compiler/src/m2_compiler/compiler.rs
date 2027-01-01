use crate::m2_compiler::M2Instruction;


pub struct M2Compiler {
    unifying: bool,

    instructions: Vec<M2Instruction>,
    pub output_program_string: String,

    // parse_tree: Option<M2ParseTree>,
}



impl M2Compiler {
    pub fn new(src: &str) -> Self {
        Self {
            unifying: false,
            instructions: vec![M2Instruction::ReadBreak],
            output_program_string: "".to_string(),
            // parse_tree: Some(M2Parser::new(src).parse().unwrap())
        }
    }

    

    pub fn compile(&mut self) { // assumes infinite registers

    }
}
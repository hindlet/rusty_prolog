use std::collections::HashMap;

use crate::{m1_compiler::{M1Instruction, M1Parser, parser::{M1Argument, M1ParseTree}}};




pub struct M1Compiler {
    unifying: bool,

    instructions: Vec<(Option<String>, M1Instruction)>,
    pub output_program_string: String,

    parse_tree: Option<M1ParseTree>,
}

impl M1Compiler {
    pub fn new(src: &str) -> Self {
        Self {
            unifying: false,
            instructions: vec![(None, M1Instruction::ReadBreak)],
            output_program_string: "".to_string(),
            parse_tree: Some(M1Parser::new(src).parse().unwrap())
        }
    }

    pub fn compile(&mut self) {
        if self.parse_tree.is_none() {
            println!("Already Compiled");
            return;
        }

        let tree = self.parse_tree.take().unwrap();
        let name_symbol = format!("{}/{}", tree.name, tree.fact_args.len());

        // handle query
        

        self.unifying = true;

        // handle fact
        

        // convert to string
        // let mut lines = vec!["M1".to_string(), format!("Registers {}", query_symbol_table.current_register.max(fact_symbol_table.current_register) - 2)];
        // for instruction in &self.instructions {lines.push(instruction.to_string());}
        // self.output_program_string = lines.join("\n");
    }
}


struct SymbolTable {
    registers: HashMap<String, (usize, bool)>,
    arguments: HashMap<String, usize>,

    pub current_argument: usize,
    pub current_register: usize
}

impl SymbolTable {
    pub fn new(argument_count: usize) -> Self {
        SymbolTable {
            registers: HashMap::new(),
            arguments: HashMap::new(),

            current_argument: 1,
            current_register: argument_count + 1
        }
    }

    pub fn get_symbol_register_index(&mut self, symbol: &str) -> (usize, bool) {
        if let Some(index) = self.registers.get_mut(symbol) {
            let result = *index;
            index.1 = true;
            result
        } else {
            let index = self.current_register;
            self.registers.insert(symbol.to_string(), (index, false));
            self.current_register += 1;
            (index, false)
        }
    }

    pub fn add_register_symbol(&mut self, symbol: &str) {
        if self.registers.contains_key(symbol) {return};

        let index = self.current_register;
        self.registers.insert(symbol.to_string(), (index, false));
        self.current_register += 1;
    }

    pub fn get_symbol_argument_index(&mut self, symbol: &str) -> usize {
        if let Some(index) = self.arguments.get_mut(symbol) {
            let result = *index;
            result
        } else {
            let index = self.current_argument;
            self.arguments.insert(symbol.to_string(), index);
            self.current_argument += 1;
            index
        }
    }

    pub fn add_argument_symbol(&mut self, symbol: &str) {
        if self.arguments.contains_key(symbol) {return};

        self.arguments.insert(symbol.to_string(), self.current_argument);
        self.current_argument += 1;
    }
}
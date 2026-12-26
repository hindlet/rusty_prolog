use std::io::Write;
use std::collections::HashMap;
use std::{fs, vec};

use crate::front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}};
use crate::m0_compiler::{M0Instruction, M0Parser};
use crate::m0_compiler::parser::{M0Argument, M0ParseTree};




pub struct M0Compiler {
    unifying: bool,


    instructions: Vec<M0Instruction>,
    pub output_program_string: String,

    parse_tree: Option<M0ParseTree>,
    
}



impl M0Compiler {
    pub fn new(src: &str) -> Self {
        Self {
            unifying: false,
            instructions: vec![M0Instruction::ReadBreak],
            output_program_string: "".to_string(),
            parse_tree: Some(M0Parser::new(src).parse().unwrap())
        }
    }

    

    pub fn compile(&mut self) { // assumes infinite registers
        if self.parse_tree.is_none() {
            println!("Already Compiled");
            return;
        }

        let tree = self.parse_tree.take().unwrap();
        let name_symbol = format!("{}/{}", tree.name, tree.program_args.len());

        // add the query
        let mut query_symbol_table = SymbolTable::new();
        self.add_arguments(&tree.query_args, &name_symbol, &name_symbol, &mut query_symbol_table, false);

        self.instructions.push(M0Instruction::ReadBreak);
        self.unifying = true;

        // add the program
        let mut program_symbol_table = SymbolTable::new();
        self.add_arguments(&tree.program_args, &name_symbol, &name_symbol, &mut program_symbol_table, true);

        // convert ot string
        let mut lines = vec!["M0".to_string(), format!("Registers {}", query_symbol_table.current_register.max(program_symbol_table.current_register) - 2)];
        for instruction in &self.instructions {lines.push(instruction.to_string());}
        self.output_program_string = lines.join("\n");
    }


    fn add_instruction(&mut self, register: (usize, bool)) {
        self.instructions.push(match (self.unifying, register.1) {
            (false, false) => M0Instruction::SetVariable(register.0),
            (false, true) => M0Instruction::SetValue(register.0),
            (true, false) => M0Instruction::UnifyVariable(register.0),
            (true, true) => M0Instruction::UnifyValue(register.0)
        });
    }


    fn add_arguments(&mut self, arguments: &Vec<M0Argument>, name: &str, symbol: &str, symbol_table: &mut SymbolTable, unify: bool) {

        // reserve registers
        let func_reg = symbol_table.get_symbol_register_index(symbol).0;
        for arg in arguments {
            symbol_table.add_symbol(&arg.get_sym());
        }

        if unify {
            self.instructions.push(M0Instruction::GetStructure(name.to_string(), func_reg));
            for arg in arguments {
                self.add_instruction(symbol_table.get_symbol_register_index(&arg.get_sym()));
            }
        }

        for arg in arguments {
            match arg {
                M0Argument::Function(name, args, sym) => {
                    self.add_arguments(args, name, sym, symbol_table, unify);
                },
                _ => {}
            }
        }
        
        if !unify {
            self.instructions.push(M0Instruction::PutStructure(name.to_string(), func_reg));
            for arg in arguments {
                self.add_instruction(symbol_table.get_symbol_register_index(&arg.get_sym()));
            }
        }
    }

    // fn write_to_file(&mut self, path: String) {
    //     let f = fs::File::create(path).unwrap();
    //     let mut writer = std::io::BufWriter::new(&f);

    //     _ = write!(&mut writer, "M0\n");
    //     for instruction in self.instructions.iter() {
    //         _ = write!(&mut writer, "{}\n", instruction);
    //     }
    // }
}

struct SymbolTable {
    contents: HashMap<String, (usize, bool)>,
    current_register: usize
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            contents: HashMap::new(),
            current_register: 1
        }
    }

    pub fn get_symbol_register_index(&mut self, symbol: &str) -> (usize, bool) {
        println!("{:?}", self.contents);
        if let Some(index) = self.contents.get_mut(symbol) {
            let result = *index;
            index.1 = true;
            result
        } else {
            let index = self.current_register;
            self.contents.insert(symbol.to_string(), (index, false));
            self.current_register += 1;
            (index, false)
        }
    }

    pub fn add_symbol(&mut self, symbol: &str) {
        if self.contents.contains_key(symbol) {return};

        let index = self.current_register;
        self.contents.insert(symbol.to_string(), (index, false));
        self.current_register += 1;
    }
}
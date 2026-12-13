use core::panic;
use std::fmt::Display;
use std::io::Write;
use std::collections::HashMap;
use std::{format, fs, vec};

use crate::front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}};
use crate::m0_compiler::M0Parser;
use crate::m0_compiler::parser::{M0Argument, M0ParseTree};




pub struct M0Compiler {
    symbol_table: HashMap<String, (usize, bool)>, // maps identifers onto registers
    curr_register: usize,
    instructions: Vec<M0Instruction>,

    parse_tree: Option<M0ParseTree>
}

#[derive(Debug)]
enum M0Instruction {
    PutStructure(String, usize, usize), // name, arg_count, register
    SetVariable(usize), // register
    SetValue(usize), // register,

    GetStructure(String, usize, usize), // name, arg_count, register
    UnifyVariable(usize), // register
    UnifyValue(usize), // register

    ReadBreak // for help with debugging
}

impl Display for M0Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            M0Instruction::GetStructure(name, arg_count, reg) => {f.write_str(&format!("GetStruct {} {} {}", arg_count, reg, name))},
            M0Instruction::UnifyVariable(reg) => {f.write_str(&format!("UnifyVar {} ", reg))},
            M0Instruction::UnifyValue(reg) => {f.write_str(&format!("UnifyVal {}", reg))},

            M0Instruction::PutStructure(name, arg_count, reg) => {f.write_str(&format!("PutStruct {} {} {}", arg_count, reg, name))},
            M0Instruction::SetVariable(reg) => {f.write_str(&format!("SetVar {} ", reg))},
            M0Instruction::SetValue(reg) => {f.write_str(&format!("SetVal {} ", reg))},

            M0Instruction::ReadBreak => f.write_str("-----------------")
        }
    }
}

impl M0Compiler {
    fn new(src: &str) -> Self {
        Self {
            symbol_table: HashMap::new(),
            curr_register: 0,
            instructions: vec![M0Instruction::ReadBreak],
            parse_tree: Some(M0Parser::new(src).parse())
        }
    }

    fn compile(&mut self) { // assumes infinite registers

        if self.parse_tree.is_none() {
            println!("Already Compiled");
            return;
        }

        let tree = self.parse_tree.take().unwrap();
        
        self.add_symbol(tree.name.clone());



        // a query processes its function arguments first, a program does not
        if tree.is_query {
            self.compile_query_args(tree.name.clone(), tree.arguments, 0, tree.name.clone());
        } else {
            self.compile_query_args(tree.name.clone(), tree.arguments.clone(), 0, tree.name.clone());
            self.instructions.push(M0Instruction::ReadBreak);
            self.compile_program_args(tree.name.clone(), 0, tree.arguments);
        }

    }

    fn add_symbol(&mut self, name: String) -> usize {
        let index = self.curr_register;
        self.symbol_table.insert(name, (index, false));
        self.curr_register += 1;
        index
    }

    fn compile_query_args(&mut self, name: String, args: Vec<Box<M0Argument>>, register: usize, symbol: String) {
        let mut to_add = Vec::new();
        let mut to_compile = Vec::new();

        let count = args.len();

        for arg in args {
            match *arg {
                M0Argument::Variable(name) => {
                    if self.symbol_table.get(&name).is_none() {
                        self.add_symbol(name.clone());
                    }
                    to_add.push(name);
                },
                M0Argument::Function(name, sub_args, symbol) => {
                    if self.symbol_table.get(&name).is_none() { // compile if we haven't
                        let index = self.add_symbol(symbol.clone());
                        to_compile.push((name.clone(), sub_args, index, symbol.clone()));
                    }
                    to_add.push(symbol);
                }
            }
        }

        for (name, sub_args, reg, symbol) in to_compile {
            self.compile_query_args(name, sub_args, reg, symbol);
        }

        self.instructions.push(M0Instruction::PutStructure(name.clone(), count, register));
        self.symbol_table.insert(symbol.clone(), (register, true));


        for name in to_add {
            if let Some((reg, exists)) =  self.symbol_table.get(&name) {
                if *exists {
                    self.instructions.push(M0Instruction::SetValue(*reg));
                } else {
                    self.instructions.push(M0Instruction::SetVariable(*reg));
                    self.symbol_table.insert(name, (*reg, true));
                }
            } else {
                let reg = self.add_symbol(name);
                self.instructions.push(M0Instruction::SetVariable(reg));
            }
        }

        // println!("{:?}", self.symbol_table);
        // println!("{}\n", name);
    }

    fn compile_program_args(&mut self, name: String, register: usize, args: Vec<Box<M0Argument>>) {
        self.instructions.push(M0Instruction::GetStructure(name, args.len(), register));

        let mut to_process = Vec::new();
        for arg in args {
            match *arg {
                M0Argument::Variable(name) => {
                    if let Some((index, _)) = self.symbol_table.get(&name) {
                        self.instructions.push(M0Instruction::UnifyValue(*index));
                    } else {
                        let reg = self.add_symbol(name);
                        self.instructions.push(M0Instruction::UnifyVariable(reg));
                    }
                },
                M0Argument::Function(name, sub_args, _) => {
                    to_process.push((name, self.curr_register, sub_args));
                    self.instructions.push(M0Instruction::UnifyVariable(self.curr_register));
                    self.curr_register += 1;
                }
            }
        }

        for (name, register, sub_args) in to_process {
            self.compile_program_args(name.clone(), register, sub_args);
        }
    }


    fn write_to_file(&mut self, path: String) {
        let f = fs::File::create(path).unwrap();
        let mut writer = std::io::BufWriter::new(&f);

        _ = write!(&mut writer, "M0\n");
        for instruction in self.instructions.iter() {
            _ = write!(&mut writer, "{}\n", instruction);
        }
    }
}


pub fn test_m0_compilation() {
    let src_one = "?-p(Z, h(Z, W), f(W))."; // query
    let src_two = "p(f(X), h(Y, f(A)), Y)."; // program

    let mut compiler = M0Compiler::new(src_one);
    compiler.compile();
    compiler.write_to_file("assets/m0_query.txt".to_string());
    let mut compiler = M0Compiler::new(src_two);
    compiler.compile();
    compiler.write_to_file("assets/m0_program.txt".to_string());
}




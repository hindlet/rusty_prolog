use std::fmt::Display;

mod parser;
mod compiler;

pub use parser::M1Parser;
pub use compiler::M1Compiler;

#[derive(Debug)]
enum M1Instruction {
    PutStructure(String, usize), // name, register
    SetVariable(usize), // register
    SetValue(usize), // register,

    GetStructure(String, usize), // name, register
    UnifyVariable(usize), // register
    UnifyValue(usize), // register

    ReadBreak, // for help with debugging

    PutVariable(usize, usize), // register, argument
    PutValue(usize, usize), // register, argument
    GetVariable(usize, usize), // register, argument
    GetValue(usize, usize), // register, argument
}

impl Display for M1Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            M1Instruction::GetStructure(name, reg) => {f.write_str(&format!("GetStruct {},x{}", name, reg))},
            M1Instruction::UnifyVariable(reg) => {f.write_str(&format!("UnifyVar x{} ", reg))},
            M1Instruction::UnifyValue(reg) => {f.write_str(&format!("UnifyVal x{}", reg))},

            M1Instruction::PutStructure(name, reg) => {f.write_str(&format!("PutStruct {},x{}", name, reg))},
            M1Instruction::SetVariable(reg) => {f.write_str(&format!("SetVar x{} ", reg))},
            M1Instruction::SetValue(reg) => {f.write_str(&format!("SetVal x{} ", reg))},

            M1Instruction::ReadBreak => f.write_str("-----------------"),

            M1Instruction::PutVariable(reg, arg) => {f.write_str(&format!("PutVar a{},x{}", reg, arg))},
            M1Instruction::PutValue(reg, arg) => {f.write_str(&format!("PutVal a{},x{}", reg, arg))},
            M1Instruction::GetVariable(reg, arg) => {f.write_str(&format!("GetVar a{},x{}", reg, arg))},
            M1Instruction::GetValue(reg, arg) => {f.write_str(&format!("GetVal a{},x{}", reg, arg))},
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{m1_compiler::{M1Parser, compiler::M1Compiler, parser::{M1Argument, M1ParseTree, M1ParserError}}, sanitise_program_string};


    #[test]
    fn test_m1_parsing() {
        let code = "
        p(f(X), h(Y, f(a)), Y).
        ?-p(Z, h(Z, W), f(W)).
        ";

        let mut parser = M1Parser::new(code);

        let parse_tree = parser.parse().unwrap();

        assert_eq!(parse_tree, M1ParseTree {
            name: "p".to_string(),
            query_args: vec![
                M1Argument::Variable('Z'),
                M1Argument::Function("h/2".to_string(), Box::new(vec![
                    M1Argument::Variable('Z'),
                    M1Argument::Variable('W'),
                ]), "h(Z, W)".to_string()),
                M1Argument::Function("f/1".to_string(), Box::new(vec![
                    M1Argument::Variable('W'),
                ]), "f(W)".to_string()),
            ],
            fact_args: vec![
                M1Argument::Function("f/1".to_string(), Box::new(vec![
                    M1Argument::Variable('X'),
                ]), "f(X)".to_string()),
                M1Argument::Function("h/2".to_string(), Box::new(vec![
                    M1Argument::Variable('Y'),
                    M1Argument::Function("f/1".to_string(), Box::new(vec![
                        M1Argument::Function("a/0".to_string(), Box::new(vec![]), "a".to_string())
                    ]), "f(a)".to_string())
                ]), "h(Y, f(a))".to_string()),
                M1Argument::Variable('Y')
            ]
        });
    }

    #[test]
    #[ignore = "Need to redo"]
    fn test_m1_parsing_errors() {
        for (code, error) in vec![
            ("-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M1ParserError::new("Code must start with ?-")),
            ("?p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M1ParserError::new("Code must start with ?-")),
            ("?-(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M1ParserError::new("Missing query identifier")),
            ("?-p(Z, h(Z, W), f(W)) p(f(X), h(Y, f(a)), Y).", M1ParserError::new("Query definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). (f(X), h(Y, f(a)), Y).", M1ParserError::new("Missing program identifier")),
            ("?-p(Z, h(Z, W), f(W)). b(f(X), h(Y, f(a)), Y).", M1ParserError::new("Query and program identifiers must match, found p and b")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y)", M1ParserError::new("No tokens remaining")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y) MORETEXT", M1ParserError::new("Program definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a))).", M1ParserError::new("Query and Program must have same number of arguments")),
        ] {
            let mut parser = M1Parser::new(code);
            assert_eq!(parser.parse(), Err(error))
        }
    }


    #[test]
    #[ignore = "this is also one of the times I think the book is wrong"]
    fn test_m1_compiling() {
        let code = "
        p(f(X), h(Y, f(a)), Y).
        ?-p(Z, h(Z, W), f(W)).
        ";

        let mut compiler = M1Compiler::new(code);
        compiler.compile();

        let ideal_program = "M1
        Registers 7
        -----------------
        PutVar x4,a1 % ?-p(Z,
        PutStruct h/2,A2 % h
        SetVal x4 % (Z,
        SetVar x5 % W),
        PutStruct f/1,a3 % f
        SetVal x5 (W)
        Call p/3 % ).

        p/3 : GetStruct f/1,a1 % p(f
        UnifyVar x4 % (X),
        GetStruct h/2,a2 % h
        UnifyVar x5 % (Y,
        UnifyVar x6 % x6),
        GetVal x5,a3 % y).
        GetStruct f/1,x6
        UnifyVar x7
        GetStruct a/0,x7
        Proceed
        ";

        assert_eq!(sanitise_program_string(&compiler.output_program_string), sanitise_program_string(ideal_program))
    }
}
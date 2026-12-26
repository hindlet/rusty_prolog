pub mod compiler;
pub mod parser;

use std::fmt::Display;

pub use parser::M0Parser;
pub use compiler::M0Compiler;


#[derive(Debug)]
enum M0Instruction {
    PutStructure(String, usize), // name, register
    SetVariable(usize), // register
    SetValue(usize), // register,

    GetStructure(String, usize), // name, register
    UnifyVariable(usize), // register
    UnifyValue(usize), // register

    ReadBreak // for help with debugging
}

impl Display for M0Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            M0Instruction::GetStructure(name, reg) => {f.write_str(&format!("GetStruct {},x{}", name, reg))},
            M0Instruction::UnifyVariable(reg) => {f.write_str(&format!("UnifyVar x{} ", reg))},
            M0Instruction::UnifyValue(reg) => {f.write_str(&format!("UnifyVal x{}", reg))},

            M0Instruction::PutStructure(name, reg) => {f.write_str(&format!("PutStruct {},x{}", name, reg))},
            M0Instruction::SetVariable(reg) => {f.write_str(&format!("SetVar x{} ", reg))},
            M0Instruction::SetValue(reg) => {f.write_str(&format!("SetVal x{} ", reg))},

            M0Instruction::ReadBreak => f.write_str("-----------------")
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{m0_compiler::{M0Parser, compiler::M0Compiler, parser::{M0Argument, M0ParseTree, M0ParserError}}, sanitise_program_string};


    #[test]
    fn test_m0_parsing() {
        let code = "
        ?-p(Z, h(Z, W), f(W)).
        p(f(X), h(Y, f(a)), Y).
        ";

        let mut parser = M0Parser::new(code);

        let parse_tree = parser.parse().unwrap();

        assert_eq!(parse_tree, M0ParseTree {
            name: 'p',
            query_args: vec![
                M0Argument::Variable('Z'),
                M0Argument::Function("h/2".to_string(), Box::new(vec![
                    M0Argument::Variable('Z'),
                    M0Argument::Variable('W'),
                ]), "h(Z, W)".to_string()),
                M0Argument::Function("f/1".to_string(), Box::new(vec![
                    M0Argument::Variable('W'),
                ]), "f(W)".to_string()),
            ],
            program_args: vec![
                M0Argument::Function("f/1".to_string(), Box::new(vec![
                    M0Argument::Variable('X'),
                ]), "f(X)".to_string()),
                M0Argument::Function("h/2".to_string(), Box::new(vec![
                    M0Argument::Variable('Y'),
                    M0Argument::Function("f/1".to_string(), Box::new(vec![
                        M0Argument::Function("a/0".to_string(), Box::new(vec![]), "a".to_string())
                    ]), "f(a)".to_string())
                ]), "h(Y, f(a))".to_string()),
                M0Argument::Variable('Y')
            ]
        });
    }

    #[test]
    fn test_m0_parsing_errors() {
        for (code, error) in vec![
            ("-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M0ParserError::new("Code must start with ?-")),
            ("?p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M0ParserError::new("Code must start with ?-")),
            ("?-(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M0ParserError::new("Missing query identifier")),
            ("?-p(Z, h(Z, W), f(W)) p(f(X), h(Y, f(a)), Y).", M0ParserError::new("Query definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). (f(X), h(Y, f(a)), Y).", M0ParserError::new("Missing program identifier")),
            ("?-p(Z, h(Z, W), f(W)). b(f(X), h(Y, f(a)), Y).", M0ParserError::new("Query and program identifiers must match, found p and b")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y)", M0ParserError::new("No tokens remaining")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y) MORETEXT", M0ParserError::new("Program definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a))).", M0ParserError::new("Query and Program must have same number of arguments")),
        ] {
            let mut parser = M0Parser::new(code);
            assert_eq!(parser.parse(), Err(error))
        }
    }


    #[test]
    fn test_m0_compiling() {
        let code = "
        ?-p(Z, h(Z, W), f(W)).
        p(f(X), h(Y, f(a)), Y).
        ";

        let mut compiler = M0Compiler::new(code);
        compiler.compile();

        let ideal_program = "M0
        Registers 6
        -----------------
        PutStruct h/2,x3 -- h(
        SetVar x2 -- Z
        SetVar x5 -- W
        PutStruct f/1,x4
        SetVal x5 -- Ref W
        PutStruct p/3,x1 -- p(
        SetVal x2 -- Ref Z
        SetVal x3 -- Ref h(Z, W)
        SetVal x4 -- Ref f(W)
        
        GetStruct p/3,x1 -- p(
        UnifyVar x2 -- unify(Z, f(X))
        UnifyVar x3 -- unify(h(Z, W), h(Y, f(a)))
        UnifyVar x4 -- unify(f(W), Y)
        GetStruct f/1,x2
        UnifyVar x5
        GetStruct h/2,x3
        UnifyVal x4
        UnifyVar x6
        GetStruct f/1,x6
        UnifyVar x7
        GetStruct a/0,x7
        ";

        assert_eq!(sanitise_program_string(&compiler.output_program_string), sanitise_program_string(ideal_program))
    }
}
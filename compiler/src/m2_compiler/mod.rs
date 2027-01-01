use std::fmt::Display;

mod compiler;
mod parser;
mod language;



#[derive(Debug)]
enum M2Instruction {
    PutStructure(String, usize), // name, register
    SetVariable(usize), // register
    SetValue(usize), // register,

    GetStructure(String, usize), // name, register
    UnifyVariable(usize), // register
    UnifyValue(usize), // register

    Call(String), // function name
    Proceed,

    PutVar(usize, usize), // register, argument
    PutVal(usize, usize), // register, argument
    GetVar(usize, usize), // register, argument
    GetVal(usize, usize), // register, argument

    Allocate(usize), // count
    Deallocate,

    ReadBreak // for help with debugging
}

impl Display for M2Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            M2Instruction::GetStructure(name, reg) => f.write_str(&format!("GetStruct {},x{}", name, reg)),
            M2Instruction::UnifyVariable(reg) => f.write_str(&format!("UnifyVar x{} ", reg)),
            M2Instruction::UnifyValue(reg) => f.write_str(&format!("UnifyVal x{}", reg)),

            M2Instruction::PutStructure(name, reg) => f.write_str(&format!("PutStruct {},x{}", name, reg)),
            M2Instruction::SetVariable(reg) => f.write_str(&format!("SetVar x{} ", reg)),
            M2Instruction::SetValue(reg) => f.write_str(&format!("SetVal x{} ", reg)),

            M2Instruction::Call(func) => f.write_str(&format!("Call {}", func)),
            M2Instruction::Proceed => f.write_str("Proceed"),

            M2Instruction::PutVar(reg, arg) => f.write_str(&format!("PutVar x{},a{}", reg, arg)),
            M2Instruction::PutVal(reg, arg) => f.write_str(&format!("PutVal x{},a{}", reg, arg)),
            M2Instruction::GetVar(reg, arg) => f.write_str(&format!("GetVar x{},a{}", reg, arg)),
            M2Instruction::GetVal(reg, arg) => f.write_str(&format!("GetVal x{},a{}", reg, arg)),

            M2Instruction::Allocate(n) => f.write_str(&format!("Allocate {}", n)),
            M2Instruction::Deallocate => f.write_str("Deallocate"),


            M2Instruction::ReadBreak => f.write_str("%-----------------%")
        }
    }
}



#[cfg(test)]
mod tests {
use crate::m2_compiler::{compiler::M2Compiler, language::{M2Argument, M2Body, M2Fact, M2ParseTree, M2Predicate, M2PredicateArgType}, parser::{M2Parser, M2ParserError}};


    #[test]
    fn test_m2_parsing() {
        let code = "
        p(X, Y) :- q(X, Z), r(Z, Y).

        q(a,b).
        r(b,c).

        ?-p(U,V).
        ";

        let mut parser = M2Parser::new(code);

        let parse_tree = parser.parse().unwrap();

        assert_eq!(parse_tree, M2ParseTree {
            body: vec![
                M2Body::Predicate(M2Predicate {
                    name: "p".to_string(),
                    args: vec![M2Argument::Variable('X'), M2Argument::Variable('Y')],
                    body: vec![
                        ("q".to_string(), vec![
                            M2Argument::Variable('X'),
                            M2Argument::Variable('Z')
                        ]),
                        ("r".to_string(), vec![
                            M2Argument::Variable('Z'),
                            M2Argument::Variable('Y')
                        ]),
                    ]
                }),
                M2Body::Fact(M2Fact {
                    name: "q".to_string(),
                    args: vec![
                        M2Argument::Function('a', Box::new(vec![])),
                        M2Argument::Function('b', Box::new(vec![]))
                    ]
                }),
                M2Body::Fact(M2Fact {
                    name: "r".to_string(),
                    args: vec![
                        M2Argument::Function('b', Box::new(vec![])),
                        M2Argument::Function('c', Box::new(vec![])),
                    ]
                })
            ],
            query_name: "p".to_string(),
            query_args: vec![M2Argument::Variable('U'), M2Argument::Variable('V')]
        });
    }

    #[test]
    #[ignore = "Need to redo"]
    fn test_m2_parsing_errors() {
        for (code, error) in vec![
            ("-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M2ParserError::new("Code must start with ?-")),
            ("?p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M2ParserError::new("Code must start with ?-")),
            ("?-(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y).", M2ParserError::new("Missing query identifier")),
            ("?-p(Z, h(Z, W), f(W)) p(f(X), h(Y, f(a)), Y).", M2ParserError::new("Query definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). (f(X), h(Y, f(a)), Y).", M2ParserError::new("Missing program identifier")),
            ("?-p(Z, h(Z, W), f(W)). b(f(X), h(Y, f(a)), Y).", M2ParserError::new("Query and program identifiers must match, found p and b")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y)", M2ParserError::new("No tokens remaining")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a)), Y) MORETEXT", M2ParserError::new("Program definition must end with .")),
            ("?-p(Z, h(Z, W), f(W)). p(f(X), h(Y, f(a))).", M2ParserError::new("Query and Program must have same number of arguments")),
        ] {
            let mut parser = M2Parser::new(code);
            // assert_eq!(parser.parse(), Err(error))
        }
    }


    #[test]
    fn test_m2_compiling() {
        let code = "
        p(X, Y) :- q(X, Z), r(Z, Y).

        q(a,b).
        r(b,c).

        ?-p(U,V).
        ";

        let mut compiler = M2Compiler::new(code);
        compiler.compile();

        let ideal_program = "M2
        Registers 5
        %%%%%%%%
        p/2 : Allocate 2
        GetVar x3,a1 % (X
        GetVar y1,a2 % Y) :-
        PutVal x3,a1 % q(X
        PutVar y2,a2 % Z),
        Call q/2
        PutVal y2,a1
        PutVal y1,a2
        Call r/2
        Deallocate
        
        q/2 : GetStruct a/0,a1 
        GetStruct b/0,a2
        Proceed
        
        r/2 : GetStruct b/0,a1
        GetStruct c/0,a2
        Proceed
        
        main : PutVar x4,a1 % ?-p(U
        PutVar x5,a2 % V
        Call p/2 % ).
        ";

        // assert_eq!(sanitise_program_string(&compiler.output_program_string), sanitise_program_string(ideal_program))
    }
}
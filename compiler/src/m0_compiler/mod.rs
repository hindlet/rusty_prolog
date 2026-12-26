// pub mod compiler;
pub mod parser;

pub use parser::M0Parser;
// pub use compiler::M0Compiler;


#[cfg(test)]
mod tests {
    use crate::m0_compiler::{M0Parser, parser::{M0Argument, M0ParseTree}};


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
                M0Argument::Function('h', vec![
                    Box::new(M0Argument::Variable('Z')),
                    Box::new(M0Argument::Variable('W')),
                ], "h/2".to_string()),
                M0Argument::Function('f', vec![
                    Box::new(M0Argument::Variable('W')),
                ], "f/1".to_string()),
            ],
            program_args: vec![
                M0Argument::Function('f', vec![
                    Box::new(M0Argument::Variable('X')),
                ], "f/1".to_string()),
                M0Argument::Function('h', vec![
                    Box::new(M0Argument::Variable('Y')),
                    Box::new(M0Argument::Function('f', vec![
                        Box::new(M0Argument::Function('a', vec![], "a/0".to_string()))
                    ], "f/1".to_string()))
                ], "h/2".to_string()),
                M0Argument::Variable('Y')
            ]
        });
    }
}
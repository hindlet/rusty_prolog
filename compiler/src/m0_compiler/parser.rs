use crate::front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}};


fn string_to_char(x: String) -> char {
    x.chars().next().expect("string is empty")
}

pub struct M0Parser {
    tokens: Vec<LexerToken>,
    token_count: usize
}

impl M0Parser {
    pub fn new(src: &str) -> Self {
        let mut tokens = Lexer::new(src).lex_all(true, true);
        tokens.reverse(); // this is to avoid using a VecDeque which is honestly probably fine to use but whatever I am tired
        let token_count = tokens.len() - 1;
        Self {
            tokens,
            token_count
        }
    }

    fn next(&mut self) -> Option<LexerToken> {
        self.token_count -= 1;
        self.tokens.pop()
    }

    fn peek(&self, n: usize) -> &LexerToken { // not safe don't care
        &self.tokens[self.token_count - n]
    }

    pub fn parse(&mut self) -> M0ParseTree {
        let is_query = if self.peek(0) == &LexerTokenType::QuestionMark {
            if self.peek(1) != &LexerTokenType::Minus {
                panic!("Source Formatted Wrong")
            }
            self.next();
            self.next();
            true
        } else {false};

        if self.peek(0) != &LexerTokenType::Identifier {
            panic!("Source Formatted Wrong")
        }

        let name = self.next().unwrap().lexemme;

        if self.next().unwrap() != LexerTokenType::LeftBracket {
            panic!("Source Formatted Wrong")
        }


        println!("{}", self.peek(0));
        // build tree
        let (arguments, _) = self.parse_function_args();


        // return
        M0ParseTree {
            is_query,
            name,
            arguments
        }
    }

    /// Returns the arguments of the function and its signature
    fn parse_function_args(&mut self) -> (Vec<Box<M0Argument>>, Vec<char>) {
        let mut args = Vec::new();
        let mut sig = Vec::new();

        let mut next = self.next().unwrap();
        while next != LexerTokenType::RightBracket {
            match next.token_type {
                LexerTokenType::Comma => {
                    sig.push(',');
                }, // next argument
                LexerTokenType::Identifier => { // argument
                    let name = next.lexemme;
                    let char = string_to_char(name.clone());
                    if char.is_lowercase() {
                        let mut func_sig = vec![char];
                        let func_args = if self.peek(0) == &LexerTokenType::LeftBracket { // function has arguments

                            self.next();
                            let (func_args, mut func_args_sig) = self.parse_function_args();

                            func_sig.push('(');
                            func_sig.append(&mut func_args_sig);
                            func_sig.push(')');
                            func_args
                        } else {Vec::new()};
                        

                        args.push(Box::new(M0Argument::Function(name, func_args, func_sig.iter().collect())));
                        sig.append(&mut func_sig);
                    } else { // variable
                        sig.push(char);
                        args.push(Box::new(M0Argument::Variable(name)));
                    }
                },
                _ => panic!("Source Formatted Wrong")
            }
            next = self.next().expect("Source Formatting Error");
        }

        (args, sig)
    }
}

// language def
#[derive(Debug, PartialEq)]
pub struct M0ParseTree {
    pub name: String,
    pub is_query: bool,
    pub arguments: Vec<Box<M0Argument>>
}

#[derive(Debug, Clone, PartialEq)]
pub enum M0Argument {
    Variable(String),
    Function(String, Vec<Box<M0Argument>>, String)
}


#[cfg(test)]
mod m0_parser_tests {


    #[test]
    fn parse_query() {
        use crate::m0_compiler::{M0Parser, parser::{M0Argument, M0ParseTree}};

        let mut parser = M0Parser::new("?-p(Z, h(Z, W), f(W)).");
        let tree = parser.parse();

        assert_eq!(tree, M0ParseTree {
            name: "p".to_string(),
            is_query: true,
            arguments: vec![
                Box::new(M0Argument::Variable("Z".to_string())),
                Box::new(M0Argument::Function("h".to_string(),
                    vec![
                        Box::new(M0Argument::Variable("Z".to_string())),
                        Box::new(M0Argument::Variable("W".to_string()))
                    ],
                    "h(Z,W)".to_string()
                )),
                Box::new(M0Argument::Function("f".to_string(),
                    vec![
                        Box::new(M0Argument::Variable("W".to_string()))
                    ],
                    "f(W)".to_string()
                )),
            ]
        })
    }

    #[test]
    fn parse_program() {
        use crate::m0_compiler::{M0Parser, parser::{M0Argument, M0ParseTree}};

        let mut parser = M0Parser::new("p(f(X), h(Y, f(a)), Y).");
        let tree = parser.parse();

        assert_eq!(tree, M0ParseTree {
            name: "p".to_string(),
            is_query: false,
            arguments: vec![
                Box::new(M0Argument::Function("f".to_string(),
                    vec![
                        Box::new(M0Argument::Variable("X".to_string()))
                    ],
                    "f(X)".to_string()
                )),
                Box::new(M0Argument::Function("h".to_string(),
                    vec![
                        Box::new(M0Argument::Variable("Y".to_string())),
                        Box::new(M0Argument::Function("f".to_string(),
                            vec![
                                Box::new(M0Argument::Function("a".to_string(),
                                    vec![],
                                    "a".to_string()
                                )),
                            ],
                            "f(a)".to_string()
                        )),
                    ],
                    "h(Y,f(a))".to_string()
                )),
                Box::new(M0Argument::Variable("Y".to_string()))
            ]
        })
    }
}
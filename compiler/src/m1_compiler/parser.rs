use crate::{front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}}, string_to_char};

pub struct M1Parser {
    tokens: Vec<LexerToken>,
    token_count: usize
}

#[derive(Debug, PartialEq)]
pub struct M1ParserError(String);
impl M1ParserError {
    pub fn new<T: ToString>(message: T) -> Self {
        M1ParserError(message.to_string())
    }
}


impl M1Parser {
    pub fn new(src: &str) -> Self {
        let mut tokens = Lexer::new(src).lex_all(true, true);
        tokens.reverse();
        let token_count = tokens.len();
        Self {
            tokens,
            token_count
        }
    }

    fn next(&mut self) -> Result<LexerToken, M1ParserError> {
        if self.token_count == 0 {
            return Err(M1ParserError::new("No tokens remaining"))
        }
        // println!("{}", self.peek(0).unwrap());
        self.token_count -= 1;
        Ok(self.tokens.pop().unwrap())
    }

    fn peek(&self, n: usize) -> Result<&LexerToken, M1ParserError> {
        if self.token_count + 1 < n  {
            return Err(M1ParserError::new("Cannot peak outside of token list"));
        }
        Ok(&self.tokens[self.token_count - n - 1])
    }

    pub fn parse(&mut self) -> Result<M1ParseTree, M1ParserError> {
        let fact_name = {
            let name = self.next()?;
            if name != LexerTokenType::Identifier {return Err(M1ParserError::new("Missing fact identifier"));}
            name.lexemme
        };

        

        let (fact_args, _) = self.parse_args()?;

        if self.next()? != LexerTokenType::Dot {return Err(M1ParserError::new("Fact definition must end with ."));}


        if self.next()? != LexerTokenType::QuestionMark {return Err(M1ParserError::new("Query must start with ?-"));}
        if self.next()? != LexerTokenType::Minus {return Err(M1ParserError::new("Query must start with ?-"));}
        let name = {
            let name = self.next()?;
            if name != LexerTokenType::Identifier {return Err(M1ParserError::new("Missing query identifier"));}
            name.lexemme
        };

        if name != fact_name {return Err(M1ParserError::new(format!("Query and fact identifiers must match, found {} and {}", name, fact_name)));}

        let (query_args, _) = self.parse_args()?;

        if self.next()? != LexerTokenType::Dot {return Err(M1ParserError::new("Query definition must end with ."));}


        if query_args.len() != fact_args.len() {return Err(M1ParserError::new("Query and Fact must have same number of arguments"));}
        
        // return
        Ok(M1ParseTree {
            name,
            query_args,
            fact_args
        })
    }

    fn parse_args(&mut self) -> Result<(Vec<M1Argument>, String), M1ParserError> {
        let mut args = Vec::new();
        let mut string = Vec::new();

        if self.next()? != LexerTokenType::LeftBracket {return Err(M1ParserError::new("Arguments must start with ("));}

        let mut next = self.next()?;
        while next != LexerTokenType::RightBracket {
            match next.token_type{
                LexerTokenType::Comma => {}, // ignore
                LexerTokenType::Identifier => {
                    
                    let name = string_to_char(next.lexemme);
                    if name.is_uppercase() { // variable
                        string.push(name.to_string());
                        args.push(M1Argument::Variable(name));
                    } else { // function
                        let (func_args, func_string): (Vec<M1Argument>, String) =  if self.peek(0)? == &LexerTokenType::LeftBracket {
                            let (parse_args, contents) = self.parse_args()?;
                            (parse_args, format!("{}({})", name, contents))
                        } else {(Vec::new(), name.to_string())};
                        let sig = format!("{}/{}", name, func_args.len());
                        string.push(func_string.clone());
                        args.push(M1Argument::Function(sig, Box::new(func_args), func_string));
                    }
                }
                _ => return Err(M1ParserError::new("Incorrect Argument formatting"))
            }


            next = self.next()?;
        }
        Ok((args, string.join(", ")))
    }
}

// language def
#[derive(Debug, PartialEq)]
pub struct M1ParseTree {
    pub name: String,

    pub query_args: Vec<M1Argument>,
    pub fact_args: Vec<M1Argument>
}

#[derive(Debug, Clone, PartialEq)]
pub enum M1Argument {
    Variable(char),
    Function(String, Box<Vec<M1Argument>>, String) // name, args, full symbol
}

impl M1Argument {
    pub fn get_sym(&self) -> String {
        match self {
            M1Argument::Variable(name) => name.to_string(),
            M1Argument::Function(_, _, symbol) => symbol.clone()
        }
    }
}
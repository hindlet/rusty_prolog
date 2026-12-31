use crate::{front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}}, string_to_char};



pub struct M0Parser {
    tokens: Vec<LexerToken>,
    token_count: usize
}

#[derive(Debug, PartialEq)]
pub struct M0ParserError(String);
impl M0ParserError {
    pub fn new<T: ToString>(message: T) -> Self {
        M0ParserError(message.to_string())
    }
}


impl M0Parser {
    pub fn new(src: &str) -> Self {
        let mut tokens = Lexer::new(src).lex_all(true, true);
        tokens.reverse(); // this is to avoid using a VecDeque which is honestly probably fine to use but whatever I am tired
        let token_count = tokens.len();
        Self {
            tokens,
            token_count
        }
    }

    fn next(&mut self) -> Result<LexerToken, M0ParserError> {
        if self.token_count == 0 {
            return Err(M0ParserError::new("No tokens remaining"))
        }
        // println!("{}", self.peek(0).unwrap());
        self.token_count -= 1;
        Ok(self.tokens.pop().unwrap())
    }

    fn peek(&self, n: usize) -> Result<&LexerToken, M0ParserError> {
        if self.token_count + 1 < n  {
            return Err(M0ParserError::new("Cannot peak outside of token list"));
        }


        Ok(&self.tokens[self.token_count - n - 1])
    }

    pub fn parse(&mut self) -> Result<M0ParseTree, M0ParserError> {
        if self.next()? != LexerTokenType::QuestionMark {return Err(M0ParserError::new("Code must start with ?-"));}
        if self.next()? != LexerTokenType::Minus {return Err(M0ParserError::new("Code must start with ?-"));}
        let name = {
            let name = self.next()?;
            if name != LexerTokenType::Identifier {return Err(M0ParserError::new("Missing query identifier"));}
            string_to_char(name.lexemme)
        };

        let (query_args, _) = self.parse_args()?;
        if self.next()? != LexerTokenType::Dot {return Err(M0ParserError::new("Query definition must end with ."));}

        {
            let program_name = {
                let name = self.next()?;
                if name != LexerTokenType::Identifier {return Err(M0ParserError::new("Missing program identifier"));}
                string_to_char(name.lexemme)
            };

            if name != program_name {return Err(M0ParserError::new(format!("Query and program identifiers must match, found {} and {}", name, program_name)));}
        }

        let (program_args, _) = self.parse_args()?;

        if self.next()? != LexerTokenType::Dot {return Err(M0ParserError::new("Program definition must end with ."));}


        if query_args.len() != program_args.len() {return Err(M0ParserError::new("Query and Program must have same number of arguments"));}
        
        // return
        Ok(M0ParseTree {
            name,
            query_args,
            program_args
        })
    }

    fn parse_args(&mut self) -> Result<(Vec<M0Argument>, String), M0ParserError> {
        let mut args = Vec::new();
        let mut string = Vec::new();

        if self.next()? != LexerTokenType::LeftBracket {return Err(M0ParserError::new("Arguments must start with ("));}

        let mut next = self.next()?;
        while next != LexerTokenType::RightBracket {
            match next.token_type{
                LexerTokenType::Comma => {}, // ignore
                LexerTokenType::Identifier => {
                    
                    let name = string_to_char(next.lexemme);
                    if name.is_uppercase() { // variable
                        string.push(name.to_string());
                        args.push(M0Argument::Variable(name));
                    } else { // function
                        let (func_args, func_string): (Vec<M0Argument>, String) =  if self.peek(0)? == &LexerTokenType::LeftBracket {
                            let (parse_args, contents) = self.parse_args()?;
                            (parse_args, format!("{}({})", name, contents))
                        } else {(Vec::new(), name.to_string())};
                        let sig = format!("{}/{}", name, func_args.len());
                        string.push(func_string.clone());
                        args.push(M0Argument::Function(sig, Box::new(func_args), func_string));
                    }
                }
                _ => return Err(M0ParserError::new("Incorrect Argument formatting"))
            }


            next = self.next()?;
        }
        Ok((args, string.join(", ")))
    }
}

// language def
#[derive(Debug, PartialEq)]
pub struct M0ParseTree {
    pub name: char,

    pub query_args: Vec<M0Argument>,
    pub program_args: Vec<M0Argument>
}

#[derive(Debug, Clone, PartialEq)]
pub enum M0Argument {
    Variable(char),
    Function(String, Box<Vec<M0Argument>>, String) // name, args, full symbol
}

impl M0Argument {
    pub fn get_sym(&self) -> String {
        match self {
            M0Argument::Variable(name) => name.to_string(),
            M0Argument::Function(_, _, symbol) => symbol.clone()
        }
    }
}
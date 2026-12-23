use crate::front_end::{lexer::Lexer, lexer_tokens::LexerToken};



pub struct M1Parser {
    tokens: Vec<LexerToken>,
    token_count: usize
}

#[derive(Debug)]
pub struct M1ParserError(String);

impl M1ParserError {
    fn new<T: ToString>(message: T) -> Self {
        Self (message.to_string())
    }
}


impl M1Parser {
    // same as M0
    pub fn new(src: &str) -> Self {
        let mut tokens = Lexer::new(src).lex_all(true, true);
        tokens.reverse(); 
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

    fn peek(&self, n: usize) -> Option<&LexerToken> { // is safe do care :)
        if n >= self.token_count {return None;}
        Some(&self.tokens[self.token_count - n])
    }

    // pub fn parse(&mut self) -> M1ParseTree {

    //     ()
    // }

    // fn parse_fact(&mut self) {

    // }

    // fn parse_query(&mut self) {

    // }
}


pub struct M1ParseTree {

}

impl M1ParseTree {
    pub fn new() -> Self {
        M1ParseTree{

        }
    }
}
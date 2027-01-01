use std::collections::HashMap;

use crate::{front_end::{lexer::Lexer, lexer_tokens::{LexerToken, LexerTokenType}}, m2_compiler::language::{M2Argument, M2Body, M2Fact, M2ParseTree, M2Predicate}, string_to_char};




pub struct M2Parser {
    tokens: Vec<LexerToken>,
    token_count: usize
}

#[derive(Debug, PartialEq)]
pub struct M2ParserError(String);
impl M2ParserError {
    pub fn new<T: ToString>(message: T) -> Self {
        M2ParserError(message.to_string())
    }
}




impl M2Parser {
    pub fn new(src: &str) -> Self {
        let mut tokens = Lexer::new(src).lex_all(true, true);
        tokens.reverse();
        let token_count = tokens.len();
        Self {
            tokens,
            token_count
        }
    }

    fn next(&mut self) -> Result<LexerToken, M2ParserError> {
        if self.token_count == 0 {
            return Err(M2ParserError::new("No tokens remaining"))
        }
        println!("{}", self.peek(0).unwrap());
        self.token_count -= 1;
        Ok(self.tokens.pop().unwrap())
    }

    fn peek(&self, n: usize) -> Result<&LexerToken, M2ParserError> {
        if self.token_count + 1 < n  {
            return Err(M2ParserError::new("Cannot peak outside of token list"));
        }


        Ok(&self.tokens[self.token_count - n - 1])
    }

    pub fn parse(&mut self) -> Result<M2ParseTree, M2ParserError> {
        let mut body = Vec::new();

        while self.peek(0)?.token_type != LexerTokenType::QueryStart {
            body.push(self.read_next()?);
        }

        self.next()?;

        let query_name = {
            let name = self.next()?;
            if name != LexerTokenType::Identifier {return Err(M2ParserError::new("Missing query identifier"));}
            name.lexemme
        };

        let query_args = self.parse_arguments()?;

        if self.next()? != LexerTokenType::Dot {return Err(M2ParserError::new("Missing full stop after query definition"))}


        Ok(M2ParseTree {
            body,
            query_name,
            query_args
        })
    }

    fn read_next(&mut self) -> Result<M2Body, M2ParserError> {

        let name = {
            let name = self.next()?;
            if name != LexerTokenType::Identifier {return Err(M2ParserError::new("Missing fact/predicate identifier"));}
            name.lexemme
        };

        let arguments = self.parse_arguments()?;

        let next = self.next()?;
        // if fact
        if next == LexerTokenType::Dot {return Ok(M2Body::Fact(M2Fact {name, args: arguments}))}

        // if predicate
        if next != LexerTokenType::FunctionStart {return Err(M2ParserError::new("Predicate must be indicated with \":-\""));}
        drop(next); // some cleanup, probably undeeded though

        let body = self.parse_predicate_body()?;

        Ok(M2Body::Predicate(M2Predicate {
            name,
            args: arguments,
            body
        }))
    }

    fn parse_arguments(&mut self) -> Result<Vec<M2Argument>, M2ParserError> {
        let mut args = Vec::new();

        if self.next()? != LexerTokenType::LeftBracket {return Err(M2ParserError::new("Arguments must start with ("));}

        let mut next = self.next()?;
        while next != LexerTokenType::RightBracket {
            match next.token_type{
                LexerTokenType::Comma => {}, // ignore
                LexerTokenType::Identifier => {
                    
                    let name = string_to_char(next.lexemme);
                    if name.is_uppercase() { // variable
                        args.push(M2Argument::Variable(name));
                    } else { // function
                        let func_args = if self.peek(0)? == &LexerTokenType::LeftBracket {
                            self.parse_arguments()?
                        } else {Vec::new()};
                        args.push(M2Argument::Function(name, Box::new(func_args)));
                    }
                }
                _ => return Err(M2ParserError::new("Incorrect Argument formatting"))
            }


            next = self.next()?;
        }

        Ok(args)
    }

    fn parse_predicate_body(&mut self) -> Result<Vec<(String, Vec<M2Argument>)>, M2ParserError> {
        let mut body = Vec::new();

        let mut next = self.next()?;
        while next != LexerTokenType::Dot {
            match next.token_type {
                LexerTokenType::Comma => {}, // ignore
                LexerTokenType::Identifier => {
                    body.push((next.lexemme, self.parse_arguments()?));
                },
                _ => return Err(M2ParserError::new("Incorrect predicate body formatting"))
            }
            next = self.next()?;
        }

        Ok(body)
    }
}



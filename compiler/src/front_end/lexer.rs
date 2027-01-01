use core::panic;
use std::{iter::Peekable, str::CharIndices, vec};

use crate::create_lexer_token;

use super::lexer_tokens::{LexerToken, LexerTokenLiteral, LexerTokenType};


/// TODO
// Look at input buffering (Section 3.2)


#[derive(Debug, Copy, Clone, PartialEq)]
pub struct LexerPosition {
    line: usize,
    column: usize
}

pub struct Lexer<'source> {
    chars: Peekable<CharIndices<'source>>, // usage of peekable from https://dev.to/simmypeet/crafting-a-compiler-in-rust-lexical-analysis-1eb1
    _source: &'source str,

    position: LexerPosition,
    grabbed: Option<LexerToken>
}

#[derive(PartialEq, Debug)]
pub enum LexerError {
    InvalidCharacterError {
        position: LexerPosition,
        character: char,
    }
}



impl<'source> Lexer<'source> {
    pub fn new(source: &'source str) -> Self {
        Lexer {
            _source: source,
            chars: source.char_indices().peekable(),
            position: LexerPosition {
                line: 0,
                column: 1
            },
            grabbed: None
        }
    }


    fn next(&mut self) -> Option<(usize, char)> {
        let next = self.chars.next();

        match next {
            Some(char) => {
                if char.1 == '\n' {
                    self.position.line += 1;
                    self.position.column = 1;
                } else {
                    self.position.column += 1;
                }
            },
            _ => {}
        }
        next
    }

    fn peek(&mut self) -> Option<&(usize, char)> {
        self.chars.peek()
    }

    // TODO: String Literals
    pub fn lex(&mut self) -> Result<LexerToken, LexerError> {
        if self.grabbed.is_some() { // check if grabbed token exists, if so, grab it
            return Ok(self.grabbed.take().unwrap())
        }

        let next = self.next();

        if next.is_none() {
            return Ok(create_lexer_token!(EndOfFile))
        }

        let next_char = next.unwrap().1;

        match next_char {

            // literals
            '0'..='9' => { // numbers
                let mut chars = vec![next_char];
                let mut float = false;
                while self.peek().is_some() {
                    match self.peek().unwrap().1 {
                        '0'..='9' => { // integer
                            chars.push(self.next().unwrap().1);
                        },
                        '.' => { // float
                            if float { // if the number is already a float, break here
                                break;
                            }
                            self.next(); // increment
                            if let Some((_, peeked)) = self.peek() {
                                if peeked.is_numeric() {
                                    chars.push('.');
                                    float = true;
                                } else { // if not a number we know it wasn't a decimal point and we can grab the full stop
                                    self.grabbed = Some(create_lexer_token!(Dot, '.'));
                                    break;
                                }
                            }

                        }
                        _ => break
                    }
                }
                let lexemme: String = chars.iter().collect();

                let token_literal =  if float {
                    LexerTokenLiteral::Float(lexemme.parse().unwrap())
                } else {
                    LexerTokenLiteral::Integer(lexemme.parse().unwrap())
                };


                Ok(LexerToken{token_type: LexerTokenType::NumberLiteral, lexemme, literal: token_literal})
            },

            // single chars
            '(' => Ok(create_lexer_token!(LeftBracket, next_char)),
            ')' => Ok(create_lexer_token!(RightBracket, next_char)),
            '{' => Ok(create_lexer_token!(LeftSquiggle, next_char)),
            '}' => Ok(create_lexer_token!(RightSquiggle, next_char)),
            '[' => Ok(create_lexer_token!(LeftSquareBracket, next_char)),
            ']' => Ok(create_lexer_token!(RightSquareBracket, next_char)),
            // ':' => Ok(create_lexer_token!(Colon, next_char)),
            ':' => {
                if self.peek().is_some() && self.peek().unwrap().1 == '-'{
                    self.next();
                    return Ok(create_lexer_token!(FunctionStart, ":-"))
                }
                Ok(create_lexer_token!(Colon, next_char))
            },
            ',' => Ok(create_lexer_token!(Comma, next_char)),
            ';' => Ok(create_lexer_token!(Semicolon, next_char)),
            '+' => Ok(create_lexer_token!(Plus, next_char)),
            '-' => Ok(create_lexer_token!(Minus, next_char)),
            '*' => Ok(create_lexer_token!(Mult, next_char)),
            '/' => Ok(create_lexer_token!(Divide, next_char)),
            '.' => Ok(create_lexer_token!(Dot, next_char)),
            '|' => Ok(create_lexer_token!(Line, next_char)),
            '_' => Ok(create_lexer_token!(Underscore, next_char)),
            '?' => {
                if self.peek().is_some() && self.peek().unwrap().1 == '-'{
                    self.next();
                    return Ok(create_lexer_token!(QueryStart, "?-"))
                }
                Ok(create_lexer_token!(QuestionMark, next_char))
            },

            // relops
            '=' => Ok(create_lexer_token!(Eq, next_char)),
            '<' => {
                if self.peek().is_some() && self.peek().unwrap().1 == '='{
                    self.next();
                    return Ok(create_lexer_token!(Leq, "<="))
                }
                Ok(create_lexer_token!(Lt, next_char))
            },
            '>' => {
                if self.peek().is_some() && self.peek().unwrap().1 == '='{
                    self.next();
                    return Ok(create_lexer_token!(Geq, ">="))
                }
                Ok(create_lexer_token!(Gt, next_char))
            },


            // white
            ' ' => Ok(create_lexer_token!(WhiteSpace, next_char)),
            '\n' => Ok(create_lexer_token!(Linebreak, next_char)),


            // identifers
            'A'..='z' => {
                let mut chars = vec![next_char];
                while self.peek().is_some() {
                    match self.peek().unwrap().1 {
                        'A'..='z' | '0'..'9' => {
                            chars.push(self.next().unwrap().1);
                        },
                        _ => break
                    }
                }
                let ident: String = chars.iter().collect();

                Ok(create_lexer_token!(Identifier, ident))
            },




            _ => Err(LexerError::InvalidCharacterError {position: self.position, character: next_char})
        }
    }

    pub fn lex_all(&mut self, ignore_whitespace: bool, ignore_linebreak: bool) -> Vec<LexerToken>{
        let mut tokens = Vec::new();
        let mut next = self.lex();

        while next.is_ok() {
            let unwr = next.unwrap();
            if unwr == LexerTokenType::EndOfFile {
                return tokens;
            }
            match unwr.token_type {
                LexerTokenType::WhiteSpace => {
                    if !ignore_whitespace {
                        tokens.push(unwr);
                    }
                },
                LexerTokenType::Linebreak => {
                    if !ignore_linebreak {
                        tokens.push(unwr);
                    }
                }
                _ => {
                    tokens.push(unwr);
                }
            }

            next = self.lex();
        }

        panic!("File Never Ended")
    }
}


#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_basic_lexing() {
        let string = "(<=)";
        let mut lexer = Lexer::new(string);
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::LeftBracket, "(".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Leq, "<=".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::RightBracket, ")".to_string(), LexerTokenLiteral::None)));
    }

    #[test]
    fn test_slightly_harder_lexing() {
        let string = "105 + 106";
        let mut lexer = Lexer::new(string);
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "105".to_string(), LexerTokenLiteral::Integer(105))));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Plus, "+".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "106".to_string(), LexerTokenLiteral::Integer(106))));

        let string = "testing = 105 + beans";
        let mut lexer = Lexer::new(string);
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Identifier, "testing".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Eq, "=".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "105".to_string(), LexerTokenLiteral::Integer(105))));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Plus, "+".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::WhiteSpace, " ".to_string(), LexerTokenLiteral::None)));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::Identifier, "beans".to_string(), LexerTokenLiteral::None)));
    }

    #[test]
    fn test_next_and_peek() {
        let string = "ABCDEF";
        let mut lexer = Lexer::new(string);

        assert_eq!(lexer.next(), Some((0, 'A')));
        assert_eq!(lexer.next(), Some((1, 'B')));
        assert_eq!(lexer.peek(), Some(&(2, 'C')));
        assert_eq!(lexer.next(), Some((2, 'C')));
        assert_eq!(lexer.peek(), Some(&(3, 'D')));
    }

    #[test]
    fn test_floating_point_lexing() {
        let string = "105. 101.205.105 10.25";
        let mut lexer = Lexer::new(string);

        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "105".to_string(), LexerTokenLiteral::Integer(105))));
        assert_eq!(lexer.lex(), Ok(create_lexer_token!(Dot, '.')));
        assert_eq!(lexer.lex(), Ok(create_lexer_token!(WhiteSpace, ' ')));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "101.205".to_string(), LexerTokenLiteral::Float(101.205))));
        assert_eq!(lexer.lex(), Ok(create_lexer_token!(Dot, '.')));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "105".to_string(), LexerTokenLiteral::Integer(105))));
        assert_eq!(lexer.lex(), Ok(create_lexer_token!(WhiteSpace, ' ')));
        assert_eq!(lexer.lex(), Ok(LexerToken::new(LexerTokenType::NumberLiteral, "10.25".to_string(), LexerTokenLiteral::Float(10.25))));
    }
}
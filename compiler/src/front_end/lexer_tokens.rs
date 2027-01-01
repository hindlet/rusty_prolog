use std::{fmt::Display, format};


/// quick macro to speed up creating tokens
#[macro_export]
macro_rules! create_lexer_token {
    ($token_type:ident) => {
        LexerToken::new(LexerTokenType::$token_type, "".to_string(), LexerTokenLiteral::None)
    };
    ($token_type:ident, $token_lexemme:ident) => {
        LexerToken::new(LexerTokenType::$token_type, $token_lexemme.to_string(), LexerTokenLiteral::None)
    };
    ($token_type:ident, $token_lexemme:literal) => {
        LexerToken::new(LexerTokenType::$token_type, $token_lexemme.to_string(), LexerTokenLiteral::None)
    };
}


#[derive(Clone, Debug, PartialEq)]
pub struct LexerToken {
    pub token_type: LexerTokenType,
    pub lexemme: String,
    pub literal: LexerTokenLiteral
}

impl LexerToken {
    pub fn new(token_type: LexerTokenType, lexemme: String, literal: LexerTokenLiteral) -> Self {
        Self {
            token_type, lexemme, literal
        }
    }

    fn to_string(&self) -> String {
        match self.token_type {
            LexerTokenType::Identifier => format!("<IDENT, {}>", self.lexemme),
            LexerTokenType::NumberLiteral => format!("<NUM, {}>", self.lexemme),
            LexerTokenType::Linebreak => "<LnBrk>".to_string(),
            LexerTokenType::WhiteSpace => "<WhtSpc>".to_string(),
            LexerTokenType::EndOfFile => "<EOF>".to_string(),
            LexerTokenType::FunctionStart => "<FuncStart>".to_string(),
            LexerTokenType::QueryStart => "<QueryStart>".to_string(),
            LexerTokenType::Eq | LexerTokenType::Leq | LexerTokenType::Lt | LexerTokenType::Geq | LexerTokenType::Gt => format!("<RELOP, {}>", self.lexemme),
            _ => format!("<{}>", self.lexemme)
        }
    }

    pub fn is_end_of_file(&self) -> bool {
        self.token_type == LexerTokenType::EndOfFile
    }

    pub fn is_blank(&self) -> bool {
        match self.token_type {
            LexerTokenType::WhiteSpace | LexerTokenType::EndOfFile | LexerTokenType::Linebreak => true,
            _ => false
        }
    }
    pub fn is_linebreak(&self) -> bool {
        self.token_type == LexerTokenType::Linebreak
    }
}


impl Display for LexerToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LexerTokenType {
    // single chars
    LeftBracket,
    RightBracket,
    LeftSquiggle,
    RightSquiggle,
    LeftSquareBracket,
    RightSquareBracket,
    Colon,
    Comma,
    Semicolon,
    Plus,
    Minus,
    Mult,
    Divide,
    Dot,
    Line,
    Underscore,
    QuestionMark,

    // relops
    Eq,
    Leq,
    Lt,
    Geq,
    Gt,


    // literals
    NumberLiteral,
    Identifier,


    // keywords
    FunctionStart, // :-
    QueryStart, // ?-


    // extras
    WhiteSpace,
    Linebreak,
    EndOfFile

}

impl PartialEq<LexerTokenType> for LexerToken {
    fn eq(&self, other: &LexerTokenType) -> bool {
        &self.token_type == other
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum LexerTokenLiteral {
    String(String),
    Integer(i64),
    Float(f64),
    Bool(bool),
    None
}
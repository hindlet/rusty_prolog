pub mod lexer;
mod symbol_table;
mod parser;
pub mod lexer_tokens;
pub mod test_parser;
pub mod m0_compiler;


#[derive(Default)]
pub struct FrontEnd {
    symbol_table: symbol_table::SymbolTable
}
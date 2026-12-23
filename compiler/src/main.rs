use std::{print, println};

use crate::{front_end::lexer::Lexer, m0_compiler::M0Parser};

mod front_end;
mod m0_compiler;
mod m1_compiler;

fn string_to_char(x: String) -> char {
    x.chars().next().expect("string is empty")
}

fn main() {
    // print_lexing("a = b + 1");
    // println!("\n-----------------");

    // let src = "
    //     allLess(_, []).
    //     allLess(V1, [V2 | Rest]) :-
    //         V2 < V1,
    //         allLess(V1, Rest).
    // ";

    // print_lexing(src);

    // print_test_parsing();

   

    // test_m0_compilation();


    let src = "?-p(Z, h(Z, W), f(W))."; // query
    let mut lexer = Lexer::new(&src);
    let tokens = lexer.lex_all(true, false);
    // for token in tokens {
    //     print!("{} ", token)
    // }

    let src = "?-p(Z, h(Z, W), f(W)).";
    let mut parser = M0Parser::new(src);
    let parse_tree = parser.parse();
    println!("{:?}", parse_tree);
}


fn print_lexing(src: &str) {
    let mut lexer = Lexer::new(src);


    for token in lexer.lex_all(true, false) {
        if token.is_linebreak() {
            println!("");
            continue;
        }
        if !token.is_end_of_file() {print!("{}", token)}
    }
    // let mut next= lexer.lex();

    // while next.is_ok() {
    //     let u_next = next.unwrap();
    //     next = lexer.lex();
    //     if u_next.is_end_of_file() {
    //         break;
    //     }
    //     if u_next == LexerTokenType::Linebreak {
    //         println!("");
    //     }
    //     if u_next.is_blank() {
    //         continue;
    //     }
    //     print!("{}", u_next);
    // }

}

fn print_test_parsing() {
    use front_end::test_parser::*;
    let test_node = TestParserList {
        lhs: Some((Box::new(TestParserList {
            lhs: Some((Box::new(TestParserList {
                lhs: None,
                rhs: TestParserDigit { int: 9 }
            }), TestParserPlusMinus::Minus)),
            rhs: TestParserDigit{int: 5}
        }), TestParserPlusMinus::Plus)),
        rhs: TestParserDigit{int: 2}
    };

    print_test_parser_list(test_node);


}
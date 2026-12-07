

pub struct TestParserList {
    pub lhs: Option<(Box<TestParserList>, TestParserPlusMinus)>,
    pub rhs: TestParserDigit
}

pub enum TestParserPlusMinus {
    Plus,
    Minus
}

pub struct TestParserDigit {
    pub int: i64
}


pub fn print_test_parser_list(list_node: TestParserList) -> usize {
    let (mut offset, connector) = if let Some((lhs, connector)) = list_node.lhs {
        (print_test_parser_list(*lhs), Some(connector))
    } else {(0, None)};

    for _ in 0..offset {
        print!("\t");
    }
        
    if let Some(con) = connector {
        match con {
            TestParserPlusMinus::Plus => {print!("+")},
            TestParserPlusMinus::Minus => {print!("-")}
        }
    }

    // for _ in 0..offset {
    //     print!("\t");
    // }

    

    println!("Digit({})", list_node.rhs.int);
    
    return 1 + offset
}
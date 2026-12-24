use std::panic;

use crate::m1_machine::{address::Address, function_sig::FunctionSig};



#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    None,
    Ref(Address),
    Str(Address),
    Function(FunctionSig)
}

impl Cell {
    pub fn same_sig(&self, other: Cell) -> bool {
        match (self, other) {
            (Cell::None, Cell::None) => true,
            (Cell::Ref(_), Cell::Ref(_)) => true,
            (Cell::Str(_), Cell::Str(_)) => true,
            (Cell::Function(_), Cell::Function(_)) => true,
            _ => false
        }
    }

    pub fn is_ref(&self) -> bool {
        match self {
            Cell::Ref(_) => true,
            _ => false
        }
    }

    /// returns the address this cell points to, and panics if it does not
    pub fn addr(&self) -> Address {
        match self {
            Cell::Ref(val) => *val,
            Cell::Str(val) => *val,
            _ => panic!("Attempt to get address from non-ref and non-str cell")
        }
    }

    /// returns the funciton signature of this cell, and panics if it does not have one
    pub fn sig(&self) -> FunctionSig {
        match self {
            Cell::Function(sig) => *sig,
            _ => panic!("Attempt to get signature from non-signature cell")
        }
    }

    pub fn to_string(&self, sigs: &Vec<String>) -> String{
        match self {
            Cell::Str(index) => format!("STR {}", index.to_string()),
            Cell::Ref(index) => format!("REF {}", index.to_string()),
            Cell::Function(sig) => format!("{}", sig.to_string(sigs)),
            _ => {"NONE".to_string()}
        }
    }
}
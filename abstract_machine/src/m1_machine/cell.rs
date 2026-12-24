use std::panic;

use crate::m1_machine::{address::M1Address, function_sig::FunctionSig};



#[derive(Clone, Copy, PartialEq, Debug)]
pub enum M1Cell {
    None,
    Ref(M1Address),
    Str(M1Address),
    Function(FunctionSig)
}

impl M1Cell {
    pub fn same_sig(&self, other: M1Cell) -> bool {
        match (self, other) {
            (M1Cell::None, M1Cell::None) => true,
            (M1Cell::Ref(_), M1Cell::Ref(_)) => true,
            (M1Cell::Str(_), M1Cell::Str(_)) => true,
            (M1Cell::Function(_), M1Cell::Function(_)) => true,
            _ => false
        }
    }

    pub fn is_ref(&self) -> bool {
        match self {
            M1Cell::Ref(_) => true,
            _ => false
        }
    }

    /// returns the address this cell points to, and panics if it does not
    pub fn addr(&self) -> M1Address {
        match self {
            M1Cell::Ref(val) => *val,
            M1Cell::Str(val) => *val,
            _ => panic!("Attempt to get address from non-ref and non-str cell")
        }
    }

    /// returns the funciton signature of this cell, and panics if it does not have one
    pub fn sig(&self) -> FunctionSig {
        match self {
            M1Cell::Function(sig) => *sig,
            _ => panic!("Attempt to get signature from non-signature cell")
        }
    }

    pub fn to_string(&self, sigs: &Vec<String>) -> String{
        match self {
            M1Cell::Str(index) => format!("STR {}", index.to_string()),
            M1Cell::Ref(index) => format!("REF {}", index.to_string()),
            M1Cell::Function(sig) => format!("{}", sig.to_string(sigs)),
            _ => {"NONE".to_string()}
        }
    }
}
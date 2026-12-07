use std::{fmt::Display, ops::{Add, AddAssign}};



#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Address {
    Heap(usize),
    Register(usize)
}

impl Address {
    pub fn to_heap(&self) -> usize {
        match self {
            Address::Heap(i) => *i,
            Address::Register(_) => panic!("Not a heap address")
        }
    }

    pub fn val(&self) -> usize {
        match self {
            Address::Heap(i) => *i,
            Address::Register(i) => *i
        }
    }

}


impl Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            Address::Heap(index) => format!("{}", index),
            Address::Register(index) => format!("{}", index)
        };
        f.write_str(&string)
    }
}


impl Add<usize> for Address {
    type Output = Address;
    fn add(self, rhs: usize) -> Self::Output {
        match self {
            Address::Heap(curr) => Address::Heap(curr + rhs),
            Address::Register(curr) => Address::Register(curr + rhs)
        }
    }
}

impl AddAssign<usize> for Address {
    fn add_assign(&mut self, rhs: usize) {
        match self {
            Address::Heap(curr) => *curr += rhs,
            Address::Register(curr) => *curr += rhs
        }
    }
}


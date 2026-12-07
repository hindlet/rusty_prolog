use std::ops::{Add, AddAssign};



/// macro for creating 
#[macro_export]
macro_rules! address {
    ($address_varient:ident, $val:ident) => {
        M1Address {
            val: $val,
            addr_type: M1AddressType::$address_varient
        }
    };
    ($address_varient:ident, $val:literal) => {
        M1Address {
            val: $val,
            addr_type: M1AddressType::$address_varient
        }
    };
    ($address_varient:ident, $val:expr) => {
        M1Address {
            val: $val,
            addr_type: M1AddressType::$address_varient
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M1Address {
    pub val: usize,
    pub addr_type: M1AddressType
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum M1AddressType {
    Heap,
    Register,
    Argument
}

impl Add<usize> for M1Address {
    type Output = M1Address;
    fn add(self, rhs: usize) -> Self::Output {
        M1Address {
            val: self.val + rhs,
            addr_type: self.addr_type
        }
    }
}

impl AddAssign<usize> for M1Address {
    fn add_assign(&mut self, rhs: usize) {
        self.val += rhs;
    }
}
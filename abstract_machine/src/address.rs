use std::{num::ParseIntError, ops::{Add, AddAssign}, str::FromStr};



/// macro for creating 
#[macro_export]
macro_rules! address {
    ($address_varient:ident, $val:ident) => {
        Address {
            val: $val,
            addr_type: AddressType::$address_varient
        }
    };
    ($address_varient:ident, $val:literal) => {
        Address {
            val: $val,
            addr_type: AddressType::$address_varient
        }
    };
    ($address_varient:ident, $val:expr) => {
        Address {
            val: $val,
            addr_type: AddressType::$address_varient
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Address {
    pub val: usize,
    pub addr_type: AddressType
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AddressType {
    Heap,
    Register,
    Stack
}


impl Address {
    pub fn from_str(s: &str) -> Result<(Self, bool), ParseIntError> {
        let mut chars = s.trim().chars();
        let addr_type = match chars.next().unwrap() {
            'X' | 'x' => (AddressType::Register, false),
            'A' | 'a' => (AddressType::Register, true),
            'H' | 'h' => (AddressType::Heap, false),
            'Y' | 'y' => (AddressType::Stack, false),
            _ => panic!("Unknown address type for {}", s) // could add proper error type here
        };

        let val_str: String = chars.collect();

        Ok((Address {
            addr_type: addr_type.0,
            val: usize::from_str(&val_str)? - 1 // we subtract 1 to allow the machine code to start at x1 instead of x0
        }, addr_type.1))
    }
    
    pub fn to_string(&self) -> String {
        let char = match self.addr_type {
            AddressType::Heap => "H",
            AddressType::Register => "X",
            AddressType::Stack => "Y",
        };
        format!("{}{}", char, self.val)
    }
}


impl Add<usize> for Address {
    type Output = Address;
    fn add(self, rhs: usize) -> Self::Output {
        Address {
            val: self.val + rhs,
            addr_type: self.addr_type
        }
    }
}

impl AddAssign<usize> for Address {
    fn add_assign(&mut self, rhs: usize) {
        self.val += rhs;
    }
}

#[cfg(test)]
mod test {
    use crate::address::{Address, AddressType};


    #[test]
    fn test_m1_address_from_string() {
        assert_eq!(Address::from_str("X1").unwrap(), (address!(Register, 0), false));
        assert_eq!(Address::from_str("A1").unwrap(), (address!(Register, 0), true));
        assert_eq!(Address::from_str("H1").unwrap(), (address!(Heap, 0), false));
        assert_eq!(Address::from_str("X20").unwrap(), (address!(Register, 19), false));
        assert_eq!(Address::from_str("H105").unwrap(), (address!(Heap, 104), false));
        
        assert_eq!(Address::from_str("x1").unwrap(), (address!(Register, 0), false));
        assert_eq!(Address::from_str("a1").unwrap(), (address!(Register, 0), true));
        assert_eq!(Address::from_str("h1").unwrap(), (address!(Heap, 0), false));
        assert_eq!(Address::from_str("x20").unwrap(), (address!(Register, 19), false));
        assert_eq!(Address::from_str("h105").unwrap(), (address!(Heap, 104), false));
    }
}
use std::{num::ParseIntError, ops::{Add, AddAssign}, str::FromStr};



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

impl FromStr for M1Address {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.trim().chars();
        let addr_type = match chars.next().unwrap() {
            'X' => M1AddressType::Register,
            'A' => M1AddressType::Argument,
            'H' => M1AddressType::Heap,
            _ => panic!("Unknown address type for {}", s) // could add proper error type here
        };

        let val_str: String = chars.collect();

        Ok(M1Address {
            addr_type,
            val: usize::from_str(&val_str)?
        })
    }
}


#[cfg(test)]
mod test {
    use std::str::FromStr;
    use crate::m1_machine::address::{M1Address, M1AddressType};


    #[test]
    fn test_m1_address_from_string() {
        assert_eq!(M1Address::from_str("X1").unwrap(), address!(Register, 1));
        assert_eq!(M1Address::from_str("A1").unwrap(), address!(Argument, 1));
        assert_eq!(M1Address::from_str("H1").unwrap(), address!(Heap, 1));
        assert_eq!(M1Address::from_str("X20").unwrap(), address!(Register, 20));
        assert_eq!(M1Address::from_str("H105").unwrap(), address!(Heap, 105));
    }
}
use std::{fs, panic};

use crate::address;
use crate::heap::Heap;

use super::function_sig::FunctionSig;
use super::address::*;
use super::cell::M1Cell;


type Address = M1Address; // easier to read


pub struct M1Machine {
    heap: Heap<M1Cell>,
    registers: Vec<M1Cell>,
    argument_count: usize,

    next_subterm_address: Address,

    mode: M1MachineMode
}

enum M1MachineMode {
    Read,
    Write
}





impl M1Machine {
    pub fn new() -> Self {
        Self {
            heap: Heap::new(),
            registers: Vec::new(),
            argument_count: 0,
            next_subterm_address: address!(Register, 0),
            mode: M1MachineMode::Read
        }
    }

    //// The layout of the file should be as follows:
    /// ```
    /// M1
    /// Registers <Register Count>
    /// Arguments <Argument Count>
    /// 
    /// ```
    pub fn run_file(&mut self, path: String) {
        let file = fs::read_to_string(path).unwrap();
        self.run(file);
        println!("Success!");
    }

    
    fn run(&mut self, code: String) {
        let lines: Vec<&str> = code.split("\n").collect();

        if lines[0] != "M1" {
            panic!("Incorrect target machine in instructions")
        }

        // get argument count line
        let arg_count: usize = {
            let arg_line_sections: Vec<&str> = lines[1].split(" ").collect();
            if arg_line_sections[0] != "Arguments" {
                panic!("Missing arguments count line")
            }
            arg_line_sections[1].parse().unwrap()
        };
        self.argument_count = arg_count;

        let register_count: usize = {
            let arg_line_sections: Vec<&str> = lines[2].split(" ").collect();
            if arg_line_sections[0] != "Registers" {
                panic!("Missing registers count line")
            }
            arg_line_sections[1].parse().unwrap()
        };

        for _ in 0..register_count {
            self.registers.push(M1Cell::None);
        }

        // need to process function name map


        // for i in 4..lines.len() {
        //     let line = lines[i];
        //     if line.is_empty() {
        //         continue;
        //     }
        //     let sections: Vec<&str> = line.split(" ").collect();
        //     match sections[0] {
        //         "PutStruct" => {
        //             self.put_structure(FunctionSig{id: sections[3].parse().unwrap(), arg_count: sections[2].parse().unwrap()}, address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "SetVal" => {
        //             self.set_value(address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "SetVar" => {
        //             self.set_variable(address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "GetStruct" => {
        //             self.get_structure(FunctionSig{id: sections[3].parse().unwrap(), arg_count: sections[2].parse().unwrap()}, address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "UnifyVar" => {
        //             self.unify_variable(address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "UnifyVal" => {
        //             self.unify_value(address!(Register, sections[1].parse().unwrap()));
        //         },
        //         "-----------------" => {self.print_heap();}, // read break
        //         _ => panic!("Unknown Instruction")
        //     }
        // }
    }

    // pub fn run_file(&mut self, path: String) {
        

    //     println!("Success!");
    // }

    ///////////////// debug
    fn print_heap(&self) {

    }

}

// helper funtions
impl M1Machine {
    fn register(&self, addr: Address) -> M1Cell {
        match addr.addr_type {
            M1AddressType::Register => {
                assert!(addr.val > self.argument_count); // safety ig??
                self.registers[addr.val]
            },
            M1AddressType::Argument => {
                assert!(addr.val <= self.argument_count); // safety ig??
                self.registers[addr.val]
            },
            _ => panic!("Attempted to access register without register address")
        }
    }

    fn register_mut(&mut self, addr: Address) -> &mut M1Cell {
        match addr.addr_type {
            M1AddressType::Register => {
                assert!(addr.val > self.argument_count); // safety ig??
                &mut self.registers[addr.val]
            },
            M1AddressType::Argument => {
                assert!(addr.val <= self.argument_count); // safety ig??
                &mut self.registers[addr.val]
            },
            _ => panic!("Attempted to access register without register address")
        }
    }
    
    fn heap(&self, addr: Address) -> M1Cell {
        match addr.addr_type {
            M1AddressType::Heap => {
                self.heap[addr.val]
            },
            _ => panic!("Attempted to access heap without heap address")
        }
    }

    fn heap_mut(&mut self, addr: Address) -> &mut M1Cell {
        match addr.addr_type {
            M1AddressType::Heap => {
                &mut self.heap[addr.val]
            },
            _ => panic!("Attempted to access heap without heap address")
        }
    }

    fn store(&self, addr: Address) -> M1Cell {
        match addr.addr_type {
            M1AddressType::Register => {
                self.registers[addr.val + self.argument_count]
            },
            M1AddressType::Argument => {
                self.registers[addr.val]
            },
            M1AddressType::Heap => {
                self.heap[addr.val]
            },
        }
    }

    fn store_mut(&mut self, addr: Address) -> &mut M1Cell {
        match addr.addr_type {
            M1AddressType::Register => {
                &mut self.registers[addr.val + self.argument_count]
            },
            M1AddressType::Argument => {
                &mut self.registers[addr.val]
            },
            M1AddressType::Heap => {
                &mut self.heap[addr.val]
            },
        }
    }

    fn deref(&self, a: Address) -> Address {
        match self.store(a) {
            M1Cell::Ref(val) => {
                if val != a {
                    self.deref(val)
                } else {
                    a
                }
            },
            _ => a
        }
    }

    /// STORE[target] <- <REF, value>
    fn bind(&mut self, target: Address, value: Address) {
        *self.store_mut(target) = M1Cell::Ref(value)
    }
}


// L0/M0 functions
impl M1Machine {
    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <STR, H+1>;
    /// HEAP[H+1] <- sig;
    /// register <- HEAP[H];
    /// H <- H+2;
    /// ```
    fn put_structure(&mut self, sig: FunctionSig, register_id: Address) {
        // let h = self.heap.add(M1Cell::Str(address!(Heap, self.heap.top() + 1)));
        // self.heap.add(M1Cell::Function(sig));
        // *self.register_mut(register_id) = self.heap[h];
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <REF, H>;
    /// register <- HEAP[H];
    /// H <- H + 1;
    /// ```
    fn set_variable(&mut self, register_id: Address) {
        // let h = self.heap.add(M1Cell::Ref(address!(Heap, self.heap.top())));
        // *self.register_mut(register_id) = self.heap[h];
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- register;
    /// H <- H + 1;
    /// ```
    fn set_value(&mut self, register_id: Address) {
        // self.heap.add(self.register(register_id));
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// addr <- deref(register);
    /// case STORE[addr] of
    ///     <REF, _> :  HEAP[H] <- <STR, H+1>;
    ///                 HEAP[H+1] <- sig;
    ///                 bind(addr, H);
    ///                 H <- H+2;
    ///                 mode <- write;
    ///     <STR, a> : if HEAP[a] = sig
    ///                 then
    ///                     begin
    ///                         S <- a + 1;
    ///                         mode <- read;
    ///                     end
    ///                 else fail <- true
    /// endcase;
    /// ```
    fn get_structure(&mut self, sig: FunctionSig, register_id: Address) {
        // let addr = self.deref(register_id);

        // match self.store(addr) {
        //     M1Cell::Ref(_) => {
        //         let h = self.heap.add(M1Cell::Str(address!(Heap, self.heap.top() + 1)));
        //         self.heap.add(M1Cell::Function(sig));
        //         self.bind(addr, address!(Heap, h));
        //         self.mode = M1MachineMode::Write;
        //     },
        //     M1Cell::Str(a) => {
        //         match self.heap(a) {
        //             M1Cell::Function(sub_sig) => {
        //                 if sig == sub_sig {
        //                     self.next_subterm_address = a + 1;
        //                     self.mode = M1MachineMode::Read;
        //                 } else {
        //                     panic!("Failed to get structure")
        //                 }
        //             },
        //             _ => panic!("Failed to get structure")
        //         }
        //     },
        //     _ => panic!("Failed to get structure")
        // }
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// case mode of
    ///     read    :   register <- HEAP[S];
    ///     write   :   HEAP[H] <- <REF, H>
    ///                 register <- HEAP[H]
    ///                 H <- h + 1;
    /// endcase;
    /// S <- S + 1;
    /// ```
    fn unify_variable(&mut self, register_id: Address) {
        // match self.mode {
        //     M1MachineMode::Read => {
        //         *self.register_mut(register_id) = self.heap(self.next_subterm_address);
        //     },
        //     M1MachineMode::Write => {
        //         let h= self.heap.add(M1Cell::Ref(address!(Heap, self.heap.top())));
        //         *self.register_mut(register_id) = self.heap[h];
        //     }
        // }
        // self.next_subterm_address += 1;
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// case mode of
    ///     read    :   unify(register, S);
    ///     write   :   HEAP[H] <- register;
    ///                 H <- H + 1;
    /// endcase;
    /// S <- S + 1;
    /// ```
    fn unify_value(&mut self, register_id: Address) {
        // match self.mode {
        //     M1MachineMode::Read => {
        //         self.unify(register_id, self.next_subterm_address);
        //     },
        //     M1MachineMode::Write => {
        //         self.heap.add(self.register(register_id));
        //     }
        // }
        // self.next_subterm_address += 1;
    }

    /// No code here I am scared
    ///
    /// I consider this function black magic and do not understand how it works yet
    fn unify(&mut self, a1: Address, a2: Address) {
        // let mut pdl = Vec::new();
        // let mut fail = false;

        // pdl.push(a1);
        // pdl.push(a2);
        
        // while !(pdl.is_empty() || fail) {
        //     let d1 = self.deref(pdl.pop().unwrap());
        //     let d2 = self.deref(pdl.pop().unwrap());

        //     if d1 != d2 {
        //         let c1 = self.store(d1);
        //         let c2 = self.store(d2);

        //         if c1.is_ref() || c2.is_ref() { // unify the bindings if they're both a reference cell
        //             self.bind(d1, d2);
        //         } else {
        //             // if we aren't binding the variables, we continue to decend to find out which variables we need to bind


        //             // this is fine since we know neither cell is a ref and they aren't functors since deref only returns REF or STR cell addresses (I think)
        //             let v1 = c1.addr();
        //             let v2 = c2.addr();

        //             let f1 = self.store(v1).sig();
        //             let f2 = self.store(v2).sig();
        //             if f1 == f2 {
        //                 for i in 1..f1.arg_count {
        //                     pdl.push(v1 + i);
        //                     pdl.push(v2 + i);
        //                 }
        //             } else {
        //                 fail = true
        //             }
        //         }
        //     }
        // }

        // if fail {
        //     panic!("Failed to unify")
        // }
    }
}


// new functions
impl M1Machine {
    fn call(&mut self) {

    }

    fn proceed(&mut self) {

    }

    fn put_variable(&mut self, register_id: Address, argument_reg_id: Address) {

    }

    fn put_value(&mut self, register_id: Address, argument_reg_id: Address) {

    }

    fn get_variable(&mut self, register_id: Address, argument_reg_id: Address) {

    }

    fn get_value(&mut self, register_id: Address, argument_reg_id: Address) {

    }
}

#[cfg(test)]
mod test {
    use crate::m1_machine::machine::M1Machine;


    #[test]
    fn m1_test_m0_query() {
        // let mut machine = M1Machine::new();
        // let query = "M1
        // Arguments 4
        // FuncNameMap p 0 h 2 f 3
        // -----------------
        // PutStruct 2 2 2
        // SetVar 1 
        // SetVar 4 
        // PutStruct 1 3 3
        // SetVal 4 
        // PutStruct 3 0 0
        // SetVal 1 
        // SetVal 2 
        // SetVal 3";
        // machine.r
    }
}
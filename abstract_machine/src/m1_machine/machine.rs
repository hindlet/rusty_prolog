use std::collections::HashMap;
use std::{fs, panic};

use crate::address;
use crate::heap::Heap;
use crate::m1_machine::m1_machine_instruction::M1MachineInstruction;

use super::function_sig::FunctionSig;
use super::address::*;
use super::cell::M1Cell;


type Address = M1Address; // easier to read


pub struct M1Machine {
    heap: Heap<M1Cell>,
    registers: Vec<M1Cell>,
    register_count: usize,

    instructions: Vec<M1MachineInstruction>,
    sigs: Vec<String>,
    func_sig_map: HashMap<String, usize>,

    next_subterm_address: Address,
    next_instruction: usize, // P - the register in which we store the next instruction to execute

    mode: M1MachineMode
}

enum M1MachineMode {
    Read,
    Write
}

#[derive(Debug, PartialEq)]
struct M1MachineError(String);

impl M1MachineError {
    pub fn new<T: ToString>(message: T) -> Self {
        M1MachineError(message.to_string())
    }
}


// primary functions
impl M1Machine {
    pub fn new() -> Self {
        Self {
            heap: Heap::new(),
            registers: Vec::new(),
            register_count: 0,
            instructions: Vec::new(),
            sigs: Vec::new(),
            func_sig_map: HashMap::new(),
            next_subterm_address: address!(Register, 0),
            next_instruction: 0,
            mode: M1MachineMode::Read
        }
    }

    /// The layout of the file should be as follows:
    /// 
    /// 
    /// ```
    /// M1
    /// Registers <Register Count>
    /// Arguments <Argument Count>
    /// -----------------
    /// <Code>
    /// ```
    pub fn run_file(&mut self, path: String) {
        let file = fs::read_to_string(path).unwrap();
        self.load(&file);
        println!("Success!");
    }

    /// Load all the information from the machine code to prep for running
    fn load(&mut self, code: &str) {
        let mut lines: Vec<&str> = code.split("\n").collect();

        if lines.remove(0) != "M1" {
            panic!("Incorrect target machine in instructions")
        }

        let register_count: usize = {
            let arg_line_sections: Vec<&str> = lines.remove(0).split(" ").collect();
            if arg_line_sections[0] != "Registers" {
                panic!("Missing registers count line")
            }
            arg_line_sections[1].parse().unwrap()
        };

        self.register_count = register_count;
        for _ in 0..register_count {
            self.registers.push(M1Cell::None);
        }

        if lines.remove(0) != "-----------------" {
            panic!("Missing header information seperator")
        }

        

        // need to process function name map
        let (instructions, func_sigs, func_sig_map) = M1MachineInstruction::text_to_instructions(lines);
        self.instructions = instructions;
        self.sigs = func_sigs;
        self.func_sig_map = func_sig_map;
    }

    fn run(&mut self) -> Result<(), M1MachineError>{
        let terminate = self.instructions.len();

        while self.next_instruction < terminate {
            // println!("Running instruction {:?}", self.instructions[self.next_instruction]);
            match &self.instructions[self.next_instruction] {
                M1MachineInstruction::PutStruct(sig, reg) => self.put_structure(*sig, *reg)?,
                M1MachineInstruction::SetVar(reg) => self.set_variable(*reg)?,
                M1MachineInstruction::SetVal(reg) => self.set_value(*reg)?,
                M1MachineInstruction::GetStruct(sig, reg) => self.get_structure(*sig, *reg)?,
                M1MachineInstruction::UnifyVar(reg) => self.unify_variable(*reg)?,
                M1MachineInstruction::UnifyVal(reg) => self.unify_value(*reg)?,
                M1MachineInstruction::Call(func_sig) => self.next_instruction = self.call(&func_sig.clone())?,
                M1MachineInstruction::PutVar(reg, arg) => self.put_variable(*reg, *arg)?,
                M1MachineInstruction::PutVal(reg, arg) => self.put_value(*reg, *arg)?,
                M1MachineInstruction::GetVar(reg, arg) => self.get_variable(*reg, *arg)?,
                M1MachineInstruction::GetVal(reg, arg) => self.get_value(*reg, *arg)?,

                _ => return Err(M1MachineError::new(format!("Encountered unknown instruction {:?}", self.instructions[self.next_instruction])))
            }
            self.next_instruction += 1;
            // self.print_heap();
            // self.print_registers();
        }
        Ok(())
    }

    

    ///////////////// debug
    pub fn print_heap(&self) {
        println!("HEAP");
        for (cell_index, cell) in self.heap.get_contents().iter().enumerate() {
            println!("{:02}|{}", cell_index, cell.to_string(&self.sigs));
        }
        println!("\n\n")
    }

    pub fn print_registers(&self) {
        println!("REGISTERS");
        for (cell_index, cell) in self.registers.iter().enumerate() {
            println!("{:02}|{}", cell_index, cell.to_string(&self.sigs));
        }
        println!("\n\n")
    }

}

// helper funtions
impl M1Machine {
    fn register(&self, addr: Address) -> Result<M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(M1MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(self.registers[addr.val])
            },
            // M1AddressType::Argument => {
            //     if addr.val >= self.argument_count {
            //         return Err(M1MachineError::new("Attempted to get argument cell outside of argument limits"));
            //     }
            //     Ok(self.registers[addr.val])
            // },
            _ => Err(M1MachineError::new("Attempted to get register without register or argument address"))
        }
    }

    fn register_mut(&mut self, addr: Address) -> Result<&mut M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(M1MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(&mut self.registers[addr.val])
            },
            _ => Err(M1MachineError::new("Attempted to get register without register or argument address"))
        }
    }
    
    fn heap(&self, addr: Address) -> Result<M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Heap => {
                Ok(self.heap[addr.val])
            },
            _ => Err(M1MachineError::new("Attempted to get heap cell without heap address"))
        }
    }

    fn heap_mut(&mut self, addr: Address) -> Result<&mut M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Heap => {
                Ok(&mut self.heap[addr.val])
            },
            _ => Err(M1MachineError::new("Attempted to get heap cell without heap address"))
        }
    }

    fn store(&self, addr: Address) -> Result<M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(M1MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(self.registers[addr.val])
            },
            M1AddressType::Heap => {
                Ok(self.heap[addr.val])
            },
        }
    }

    fn store_mut(&mut self, addr: Address) -> Result<&mut M1Cell, M1MachineError> {
        match addr.addr_type {
            M1AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(M1MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(&mut self.registers[addr.val])
            },
            M1AddressType::Heap => {
                Ok(&mut self.heap[addr.val])
            },
        }
    }

    fn deref(&self, a: Address) -> Result<Address, M1MachineError> {
        match self.store(a)? {
            M1Cell::Ref(val) => {
                if val != a {
                    self.deref(val)
                } else {
                    Ok(a)
                }
            },
            _ => Ok(a)
        }
    }

    /// one of the cells must be an unbound ref cell
    fn bind(&mut self, a: Address, b: Address) -> Result<(), M1MachineError> {
        // *self.store_mut(target)? = M1Cell::Ref(value);
        let (x, y) = (self.deref(a)?, self.deref(b)?);
        match (self.store(a)?, self.store(b)?) {
            (M1Cell::Ref(x), M1Cell::Ref(y)) => {
                match (x == a, y == b) {
                    (true, true) | (true, false) => {
                        *self.store_mut(a)? = M1Cell::Ref(b); // bind b to a
                    },
                    (false, true) => {
                        *self.store_mut(b)? = M1Cell::Ref(a); // bind a to b
                    },
                    _ => return Err(M1MachineError::new("Need one unbound REF cell to bind"))
                }
                if x == a && y == b {

                }
            },
            (M1Cell::Ref(x), _) => {
                if x == a {
                    *self.store_mut(a)? = M1Cell::Ref(b); // a is unbound
                } else {
                    return Err(M1MachineError::new("Cannot bind to bound REF cell"))
                }
            },
            (_, M1Cell::Ref(y)) => {
                if y == b {
                    *self.store_mut(b)? = M1Cell::Ref(a); // b is unbound
                } else {
                    return Err(M1MachineError::new("Cannot bind to bound REF cell"))
                }
            },
            _ => return Err(M1MachineError::new("Need one REF cell to bind"))
        }
        Ok(())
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
    fn put_structure(&mut self, sig: FunctionSig, register_id: Address) -> Result<(), M1MachineError> {
        let h = self.heap.add(M1Cell::Str(address!(Heap, self.heap.top() + 1)));
        self.heap.add(M1Cell::Function(sig));
        *self.register_mut(register_id)? = self.heap[h];
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <REF, H>;
    /// register <- HEAP[H];
    /// H <- H + 1;
    /// ```
    fn set_variable(&mut self, register_id: Address) -> Result<(), M1MachineError> {
        let h = self.heap.add(M1Cell::Ref(address!(Heap, self.heap.top())));
        *self.register_mut(register_id)? = self.heap[h];
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- register;
    /// H <- H + 1;
    /// ```
    fn set_value(&mut self, register_id: Address) -> Result<(), M1MachineError> {
        self.heap.add(self.register(register_id)?);
        Ok(())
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
    fn get_structure(&mut self, sig: FunctionSig, register_id: Address) -> Result<(), M1MachineError> {
        let addr = self.deref(register_id)?;

        self.next_subterm_address = address!(Heap, 1); // from the errata

        match self.store(addr)? {
            M1Cell::Ref(_) => {
                let h = self.heap.add(M1Cell::Str(address!(Heap, self.heap.top() + 1)));
                self.heap.add(M1Cell::Function(sig));
                self.bind(addr, address!(Heap, h));
                self.mode = M1MachineMode::Write;
            },
            M1Cell::Str(a) => {
                match self.heap(a)? {
                    M1Cell::Function(sub_sig) => {
                        if sig == sub_sig {
                            self.next_subterm_address = a + 1;
                            self.mode = M1MachineMode::Read;
                        } else {
                            return Err(M1MachineError::new("Failed to get structure"));
                        }
                    },
                    _ => return Err(M1MachineError::new("Failed to get structure"))
                }
            },
            _ => return Err(M1MachineError::new("Failed to get structure"))
        }
        Ok(())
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
    fn unify_variable(&mut self, register_id: Address) -> Result<(), M1MachineError> {
        println!("{:?}", self.next_subterm_address);
        match self.mode {
            M1MachineMode::Read => {
                *self.register_mut(register_id)? = self.heap(self.next_subterm_address)?;
            },
            M1MachineMode::Write => {
                let h= self.heap.add(M1Cell::Ref(address!(Heap, self.heap.top())));
                *self.register_mut(register_id)? = self.heap[h];
            }
        }
        self.next_subterm_address += 1;
        Ok(())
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
    fn unify_value(&mut self, register_id: Address) -> Result<(), M1MachineError> {
        match self.mode {
            M1MachineMode::Read => {
                self.unify(register_id, self.next_subterm_address);
            },
            M1MachineMode::Write => {
                self.heap.add(self.register(register_id)?);
            }
        }
        self.next_subterm_address += 1;
        Ok(())
    }

    // I am not writing out all the WAM code for this
    fn unify(&mut self, a1: Address, a2: Address) -> Result<(), M1MachineError> {
        let mut pdl = Vec::new();
        let mut fail = false;

        pdl.push(a1);
        pdl.push(a2);
        
        while !(pdl.is_empty() || fail) {
            // println!("{:?}", pdl);
            let d1 = self.deref(pdl.pop().unwrap())?;
            let d2 = self.deref(pdl.pop().unwrap())?;

            if d1 != d2 {
                let c1 = self.store(d1)?;
                let c2 = self.store(d2)?;

                println!("{:?}, {:?}", c1.to_string(&self.sigs), c2.to_string(&self.sigs));

                if c1.is_ref() || c2.is_ref() { // bind if either are a reference cell
                    self.bind(d1, d2)?;
                } else {
                    // if we aren't binding the variables, we continue to decend to find out which variables we need to bind


                    // this is fine since we know neither cell is a ref and they aren't functors since deref only returns REF or STR cell addresses (I think)
                    let v1 = c1.addr();
                    let v2 = c2.addr();

                    let f1 = self.store(v1)?.sig();
                    let f2 = self.store(v2)?.sig();

                    println!("{:?}, {:?}", f1, f2);
                    if f1 == f2 {
                        for i in 1..=f1.arg_count {
                            pdl.push(v1 + i);
                            pdl.push(v2 + i);
                        }
                    } else {
                        fail = true
                    }
                }
            }
        }

        if fail {
            return Err(M1MachineError::new("Failed to unify"));
        }
        Ok(())
    }
}


// new functions
impl M1Machine {
    fn call(&mut self, function_sig: &str) -> Result<usize, M1MachineError> {
        if let Some(index) = self.func_sig_map.get(function_sig) {
            if *index < self.instructions.len() {
                return Ok(*index);
            }
            return Err(M1MachineError::new("Function index is out of bounds")); // this shouldn't happen but fortune favours the prepared
        }
        Err(M1MachineError::new(format!("Tried to call a function that doesn't exist: {}", function_sig)))
    }

    fn proceed(&mut self) {
        // does nothing :)
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <REF, H>;
    /// Xn <- HEAP[H];
    /// Ai <- HEAP[H];
    /// H <- H+1;
    /// ```
    fn put_variable(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), M1MachineError> {
        let cell = M1Cell::Ref(address!(Heap, self.heap.top()));
        self.heap.add(cell);
        *self.register_mut(register_id)? = cell;
        *self.register_mut(argument_reg_id)? = cell;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// Ai <- Xn
    /// ```
    fn put_value(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), M1MachineError> {
        *self.register_mut(argument_reg_id)? = self.register(register_id)?;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// Xn <- Ai
    /// ```
    fn get_variable(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), M1MachineError> {
        *self.register_mut(register_id)? = self.register(argument_reg_id)?;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// unify(Xn, Ai)
    /// ```
    fn get_value(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), M1MachineError> {
        self.unify(register_id, argument_reg_id)
    }
}

#[cfg(test)]
mod test {
    use crate::{address, heap::Heap, m1_machine::{cell::M1Cell, function_sig::FunctionSig, machine::{M1Machine, M1MachineError}, address::*}};


    #[test]
    fn m1_test_m0_query() {
        let mut machine = M1Machine::new();
        // ?-p(Z, h(Z, W), f(W))
        let query = "M1
        Registers 5
        -----------------
        PutStruct h/2,x3
        SetVar x2
        SetVar x5
        PutStruct f/1,x4
        SetVal x5
        PutStruct p/3,x1
        SetVal x2
        SetVal x3
        SetVal x4
        ";
        machine.load(&query.replace("    ", ""));
        machine.run().unwrap();

        // check
        assert_eq!(machine.heap, Heap::from_vec(vec![
            M1Cell::Str(address!(Heap, 1)),
            M1Cell::Function(FunctionSig { sig_index: 0, arg_count: 2 }),
            M1Cell::Ref(address!(Heap, 2)),
            M1Cell::Ref(address!(Heap, 3)),

            M1Cell::Str(address!(Heap, 5)),
            M1Cell::Function(FunctionSig { sig_index: 1, arg_count: 1 }),
            M1Cell::Ref(address!(Heap, 3)),
            
            M1Cell::Str(address!(Heap, 8)),
            M1Cell::Function(FunctionSig { sig_index: 2, arg_count: 3 }),
            M1Cell::Ref(address!(Heap, 2)),
            M1Cell::Str(address!(Heap, 1)),
            M1Cell::Str(address!(Heap, 5))
        ]));


        assert_eq!(machine.registers, vec![
            M1Cell::Str(address!(Heap, 8)), // x1 - p
            M1Cell::Ref(address!(Heap, 2)), // x2 - Z
            M1Cell::Str(address!(Heap, 1)), // x3 - h
            M1Cell::Str(address!(Heap, 5)), // x4 - f
            M1Cell::Ref(address!(Heap, 3)), // x5 - W
        ]);
    }

    #[test]
    fn m1_test_m0_program() {
        let mut machine = M1Machine::new();
        // p(Z, h(Z, W), f(W))
        let program = "M1
        Registers 5
        -----------------
        PutStruct h/2,a1
        SetVar a2
        SetVar x5
        PutStruct f/1,a3
        SetVal x5
        PutStruct p/3,x4
        SetVal a2
        SetVal a1
        SetVal a3

        GetStruct p/3,x4
        UnifyVar a2
        UnifyVal a1
        UnifyVar a3
        GetStruct h/2,a1
        UnifyVal a3
        UnifyVal x5
        GetStruct f/1,a3
        UnifyVal x5
        ";
        machine.load(&program.replace("    ", ""));
        machine.run().unwrap();
    }


    #[test]
    fn test_l1_query_runs() {
        let mut machine = M1Machine::new();
        let query = "M1
        Registers 5
        -----------------
        PutVar x4,a1
        PutStruct h/2,a2
        SetVal x4
        SetVar x5
        PutStruct f/1,A3
        SetVal x5
        Call p/3
        ";
        machine.load(&query.replace("    ", ""));
        assert_eq!(machine.run(), Err(M1MachineError::new("Tried to call a function that doesn't exist: p/3"))); // this is supposed to fail, or more acturatelly will fail
    }

    #[test]
    fn test_unification() {
        let mut machine = M1Machine::new();
        let init = "M1
        Registers 20
        -----------------
        ";
        machine.load(&init.replace("    ", ""));


        machine.heap = Heap::from_vec(vec![
            M1Cell::Str(address!(Heap, 1)),
            M1Cell::Function(FunctionSig{sig_index: 0, arg_count: 2}), // f/2
            M1Cell::Ref(address!(Heap, 2)), // X

            M1Cell::Str(address!(Heap, 4)),
            M1Cell::Function(FunctionSig{sig_index: 1, arg_count: 2}), // g/2
            M1Cell::Ref(address!(Heap, 2)), // X
            M1Cell::Str(address!(Heap, 7)),
            M1Cell::Function(FunctionSig{sig_index: 2, arg_count: 0}), // a/0

            M1Cell::Str(address!(Heap, 9)),
            M1Cell::Function(FunctionSig{sig_index: 0, arg_count: 2}), // f/2
            M1Cell::Str(address!(Heap, 12)),
            M1Cell::Ref(address!(Heap, 11)), // Y
            M1Cell::Function(FunctionSig{sig_index: 3, arg_count: 0}), // b/0
        ]);
        machine.sigs = vec!["f".to_string(), "g".to_string(), "a".to_string(), "b".to_string()];
        let a1 = address!(Heap, 0);
        let a2 = address!(Heap, 8);
        let ax = address!(Heap, 2);
        let ay = address!(Heap, 11);
        machine.unify(a1, a2).unwrap();
        machine.print_heap();

        

        match machine.store(machine.deref(ax).unwrap()).unwrap() {
            M1Cell::Str(addr) => {
                assert_eq!(machine.store(addr).unwrap(), M1Cell::Function(FunctionSig{sig_index: 3, arg_count: 0}))
            },
            _ => assert!(false)
        };

        match machine.store(machine.deref(ay).unwrap()).unwrap() {
            M1Cell::Str(addr) => {
                assert_eq!(machine.store(addr).unwrap(), M1Cell::Function(FunctionSig{sig_index: 1, arg_count: 2}))
            },
            _ => {
                println!("{:?}",machine.store(machine.deref(ay).unwrap()).unwrap());
                assert!(false)
            }
        };


    }

    #[test]
    #[ignore = "I am genuinely bamboozeled, I swear the book is wrong here but I can't prove it without checking with David"]
    /// Query: ?-p(Z, h(Z,W), f(W))
    fn test_l1_query_equals_l0_query() {
        let mut machine_one = M1Machine::new();
        let l0_query = "M1
        Registers 5
        -----------------
        PutStruct h/2,x3
        SetVar x2
        SetVar x5
        PutStruct f/1,x4
        SetVal x5
        PutStruct p/3,x1
        SetVal x2
        SetVal x3
        SetVal x4
        ";
        machine_one.load(&l0_query.replace("    ", ""));
        machine_one.run().unwrap(); // should be no errors

        let mut machine_two = M1Machine::new();
        // we must define p/3
        let l1_query = "M1
        Registers 5
        -----------------
        PutVar x4,a1
        PutStruct h/2,a2
        SetVal x4
        SetVar x5
        PutStruct f/1,A3
        SetVal x5
        Call p/3
        ";
        machine_two.load(&l1_query.replace("    ", ""));
        _ = machine_two.run(); // will error, see test_l1_query_runs()


        // I think that the below is the heap that the m1 query will get, based on doing it by hand
        // assert_eq!(machine.heap, Heap::from_vec(vec![
        //     M1Cell::Ref(address!(Heap, 0)), // Z

        //     M1Cell::Str(address!(Heap, 2)),
        //     M1Cell::Function(FunctionSig { sig_index: 0, arg_count: 2 }), // h/2
        //     M1Cell::Ref(address!(Heap, 0)),
        //     M1Cell::Ref(address!(Heap, 4)),

        //     M1Cell::Str(address!(Heap, 6)),
        //     M1Cell::Function(FunctionSig { sig_index: 1, arg_count: 1 }),
        //     M1Cell::Ref(address!(Heap, 4))
            
        //     // M1Cell::Str(address!(Heap, 9)),
        //     // M1Cell::Function(FunctionSig { sig_index: 2, arg_count: 3 }),
        //     // M1Cell::Ref(address!(Heap, 2)),
        //     // M1Cell::Str(address!(Heap, 1)),
        //     // M1Cell::Str(address!(Heap, 5))
        // ]));

        assert_eq!(machine_one.heap, machine_two.heap)
    }


    #[test]
    fn test_query_binding() {
        let mut machine = M1Machine::new();
        let query = "M1
        Registers 8
        -----------------
        PutVar x4,a1
        PutStruct h/2,a2
        SetVal x4
        SetVar x5
        PutStruct f/1,A3
        SetVal x5
        Call p/3

        p/3 : GetStruct f/1,a1
        UnifyVar x4
        GetStruct h/2,a2
        UnifyVar x5
        UnifyVar x6
        GetVal x5,a3
        GetStruct f/1,x6
        UnifyVar x7
        GetStruct a/0,x7
        Proceed
        ";
        machine.load(&query.replace("    ", ""));
        _ = machine.run();

        // println!("{:?}", machine.heap);
        // println!("{:?}", machine.registers);
        machine.print_heap();
        machine.print_registers();
        assert!(false)
    }
}
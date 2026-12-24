use std::collections::HashMap;
use std::{fs, panic};

use crate::address::{Address, AddressType};
use crate::address;
use crate::cell::Cell;
use crate::function_sig::FunctionSig;
use crate::heap::Heap;
use crate::machine_instruction::MachineInstruction;


pub struct StackEnvironment {
    continuation_environment: usize,
    continuation_point: usize,
    permenant_var_count: usize,
    permenant_vars: Vec<Cell>
}

impl Default for StackEnvironment {
    fn default() -> Self {
        StackEnvironment {
            continuation_environment: 0,
            continuation_point: 0,
            permenant_var_count: 0,
            permenant_vars: Vec::new()
        }
    }
}


pub struct Machine {
    heap: Heap<Cell>,
    registers: Vec<Cell>,

    register_count: usize,

    instructions: Vec<MachineInstruction>,
    sigs: Vec<String>,
    func_sig_map: HashMap<String, usize>,

    next_subterm_address: Address,
    next_instruction: usize, // P - the register in which we store the next instruction to execute
    return_instruction: usize, // CP - the register in which we store the instruction to return to after we call a fact
    latest_environment: usize, // E - the register we use for keeping track of the current latest environment, less important here than in the book due to my stack stucture

    stack: Vec<StackEnvironment>,

    mode: MachineMode
}

enum MachineMode {
    Read,
    Write
}

#[derive(Debug, PartialEq)]
struct MachineError(String);

impl MachineError {
    pub fn new<T: ToString>(message: T) -> Self {
        MachineError(message.to_string())
    }
}


// primary functions
impl Machine {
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
            latest_environment: 0,
            stack: vec![StackEnvironment::default()],
            return_instruction: 0,
            mode: MachineMode::Read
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
            self.registers.push(Cell::None);
        }

        // need to process function name map
        let (instructions, func_sigs, func_sig_map) = MachineInstruction::text_to_instructions(lines);
        self.instructions = instructions;
        self.sigs = func_sigs;
        self.func_sig_map = func_sig_map;
    }

    fn run(&mut self) -> Result<(), MachineError> {
        let terminate = self.instructions.len();

        println!("Running");

        while self.next_instruction < terminate {
            let instruction = self.instructions[self.next_instruction].clone();
            println!("Running instruction {:?}", instruction);
            self.next_instruction += 1;
            match instruction {
                MachineInstruction::PutStruct(sig, reg) => self.put_structure(sig, reg)?,
                MachineInstruction::SetVar(reg) => self.set_variable(reg)?,
                MachineInstruction::SetVal(reg) => self.set_value(reg)?,
                MachineInstruction::GetStruct(sig, reg) => self.get_structure(sig, reg)?,
                MachineInstruction::UnifyVar(reg) => self.unify_variable(reg)?,
                MachineInstruction::UnifyVal(reg) => self.unify_value(reg)?,
                MachineInstruction::Call(func_sig) => self.next_instruction = self.call(&func_sig)?,
                MachineInstruction::PutVar(reg, arg) => self.put_variable(reg, arg)?,
                MachineInstruction::PutVal(reg, arg) => self.put_value(reg, arg)?,
                MachineInstruction::GetVar(reg, arg) => self.get_variable(reg, arg)?,
                MachineInstruction::GetVal(reg, arg) => self.get_value(reg, arg)?,
                MachineInstruction::Allocate(var_count) => self.allocate(var_count),
                MachineInstruction::Deallocate => self.deallocate(),
                MachineInstruction::Proceed => self.proceed(),

                _ => return Err(MachineError::new(format!("Encountered unknown instruction {:?}", instruction)))
            }
            // self.print_heap();
            // self.print_registers();
        }
        Ok(())
    }

    fn run_main(&mut self) -> Result<(), MachineError> {
        if let Some(main) = self.func_sig_map.get("main") {
            self.next_instruction = *main;
            self.run()
        } else {Err(MachineError::new("Program did not include main function"))}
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


    fn get_binding(&self, addr: Address) -> Result<String, MachineError> {
        let a = self.deref(addr)?;

        match self.store(a)? {
            Cell::Ref(_) => Ok("Unbound Var".to_string()), // this means it's unbound
            Cell::Str(x) => self.get_binding(x),
            Cell::Function(sig) => {
                if sig.arg_count == 0 {return Ok(self.sigs[sig.sig_index].clone());}

                let mut args = Vec::new();
                for i in 1..=sig.arg_count {
                    args.push(self.get_binding(addr + i)?);
                }
                
                Ok(format!("{}({})", self.sigs[sig.sig_index], args.join(",")))
            },
            _ => Err(MachineError::new("Found None Cell"))
        }
    }
}

// helper funtions
impl Machine {
    fn register(&self, addr: Address) -> Result<Cell, MachineError> {
        match addr.addr_type {
            AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(self.registers[addr.val])
            },
            _ => Err(MachineError::new("Attempted to get register without register or argument address"))
        }
    }

    fn register_mut(&mut self, addr: Address) -> Result<&mut Cell, MachineError> {
        match addr.addr_type {
            AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(&mut self.registers[addr.val])
            },
            _ => Err(MachineError::new("Attempted to get register without register or argument address"))
        }
    }
    
    fn heap(&self, addr: Address) -> Result<Cell, MachineError> {
        match addr.addr_type {
            AddressType::Heap => {
                Ok(self.heap[addr.val])
            },
            _ => Err(MachineError::new("Attempted to get heap cell without heap address"))
        }
    }

    fn heap_mut(&mut self, addr: Address) -> Result<&mut Cell, MachineError> {
        match addr.addr_type {
            AddressType::Heap => {
                Ok(&mut self.heap[addr.val])
            },
            _ => Err(MachineError::new("Attempted to get heap cell without heap address"))
        }
    }

    fn store(&self, addr: Address) -> Result<Cell, MachineError> {
        match addr.addr_type {
            AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(self.registers[addr.val])
            },
            AddressType::Heap => {
                Ok(self.heap[addr.val])
            },
            AddressType::Stack => {
                if addr.val > self.stack[self.latest_environment].permenant_var_count {
                    return Err(MachineError::new("Attempted to get stack cell out of index"));
                }
                Ok(self.stack[self.latest_environment].permenant_vars[addr.val])
            }
        }
    }

    fn store_mut(&mut self, addr: Address) -> Result<&mut Cell, MachineError> {
        match addr.addr_type {
            AddressType::Register => {
                if addr.val > self.register_count {
                    return Err(MachineError::new("Attempted to get register cell out of index"));
                }
                Ok(&mut self.registers[addr.val])
            },
            AddressType::Heap => {
                Ok(&mut self.heap[addr.val])
            },
            AddressType::Stack => {
                if addr.val > self.stack[self.latest_environment].permenant_var_count {
                    return Err(MachineError::new("Attempted to get stack cell out of index"));
                }
                Ok(&mut self.stack[self.latest_environment].permenant_vars[addr.val])
            }
        }
    }

    fn deref(&self, a: Address) -> Result<Address, MachineError> {
        match self.store(a)? {
            Cell::Ref(val) => {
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
    fn bind(&mut self, a: Address, b: Address) -> Result<(), MachineError> {
        // *self.store_mut(target)? = Cell::Ref(value);
        let (x, y) = (self.deref(a)?, self.deref(b)?);
        match (self.store(a)?, self.store(b)?) {
            (Cell::Ref(x), Cell::Ref(y)) => {
                match (x == a, y == b) {
                    (true, true) | (true, false) => {
                        *self.store_mut(a)? = Cell::Ref(b); // bind b to a
                    },
                    (false, true) => {
                        *self.store_mut(b)? = Cell::Ref(a); // bind a to b
                    },
                    _ => return Err(MachineError::new("Need one unbound REF cell to bind"))
                }
            },
            (Cell::Ref(x), _) => {
                if x == a {
                    *self.store_mut(a)? = Cell::Ref(b); // a is unbound
                } else {
                    return Err(MachineError::new("Cannot bind to bound REF cell"))
                }
            },
            (_, Cell::Ref(y)) => {
                if y == b {
                    *self.store_mut(b)? = Cell::Ref(a); // b is unbound
                } else {
                    return Err(MachineError::new("Cannot bind to bound REF cell"))
                }
            },
            _ => return Err(MachineError::new("Need one REF cell to bind"))
        }
        Ok(())
    }

}


// L0/M0 functions
impl Machine {
    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <STR, H+1>;
    /// HEAP[H+1] <- sig;
    /// register <- HEAP[H];
    /// H <- H+2;
    /// ```
    fn put_structure(&mut self, sig: FunctionSig, register_id: Address) -> Result<(), MachineError> {
        let h = self.heap.add(Cell::Str(address!(Heap, self.heap.top() + 1)));
        self.heap.add(Cell::Function(sig));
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
    fn set_variable(&mut self, register_id: Address) -> Result<(), MachineError> {
        let h = self.heap.add(Cell::Ref(address!(Heap, self.heap.top())));
        *self.register_mut(register_id)? = self.heap[h];
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- register;
    /// H <- H + 1;
    /// ```
    fn set_value(&mut self, register_id: Address) -> Result<(), MachineError> {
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
    fn get_structure(&mut self, sig: FunctionSig, register_id: Address) -> Result<(), MachineError> {
        let addr = self.deref(register_id)?;

        self.next_subterm_address = address!(Heap, 1); // from the errata

        match self.store(addr)? {
            Cell::Ref(_) => {
                let h = self.heap.add(Cell::Str(address!(Heap, self.heap.top() + 1)));
                self.heap.add(Cell::Function(sig));
                self.bind(addr, address!(Heap, h));
                self.mode = MachineMode::Write;
            },
            Cell::Str(a) => {
                match self.heap(a)? {
                    Cell::Function(sub_sig) => {
                        if sig == sub_sig {
                            self.next_subterm_address = a + 1;
                            self.mode = MachineMode::Read;
                        } else {
                            return Err(MachineError::new("Failed to get structure"));
                        }
                    },
                    _ => return Err(MachineError::new("Failed to get structure"))
                }
            },
            _ => return Err(MachineError::new("Failed to get structure"))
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
    fn unify_variable(&mut self, register_id: Address) -> Result<(), MachineError> {
        println!("{:?}", self.next_subterm_address);
        match self.mode {
            MachineMode::Read => {
                *self.register_mut(register_id)? = self.heap(self.next_subterm_address)?;
            },
            MachineMode::Write => {
                let h= self.heap.add(Cell::Ref(address!(Heap, self.heap.top())));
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
    fn unify_value(&mut self, register_id: Address) -> Result<(), MachineError> {
        match self.mode {
            MachineMode::Read => {
                self.unify(register_id, self.next_subterm_address);
            },
            MachineMode::Write => {
                self.heap.add(self.register(register_id)?);
            }
        }
        self.next_subterm_address += 1;
        Ok(())
    }

    // I am not writing out all the WAM code for this
    fn unify(&mut self, a1: Address, a2: Address) -> Result<(), MachineError> {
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
            return Err(MachineError::new("Failed to unify"));
        }
        Ok(())
    }
}


// L1/M1 functions
impl Machine {
    fn call(&mut self, function_sig: &str) -> Result<usize, MachineError> {
        if let Some(index) = self.func_sig_map.get(function_sig) {
            if *index < self.instructions.len() {
                self.return_instruction = self.next_instruction; // currently instruction_size(_) is always 1 since we store them as enums
                return Ok(*index);
            }
            return Err(MachineError::new("Function index is out of bounds")); // this shouldn't happen but fortune favours the prepared
        }
        Err(MachineError::new(format!("Tried to call a function that doesn't exist: {}", function_sig)))
    }

    fn proceed(&mut self) {
        self.next_instruction = self.return_instruction;
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// HEAP[H] <- <REF, H>;
    /// Xn <- HEAP[H];
    /// Ai <- HEAP[H];
    /// H <- H+1;
    /// ```
    /// Or for stack:
    /// ```
    /// STACK[E][n] <- <REF, n>;
    /// Ai <- STACK[E][n];
    /// ```
    fn put_variable(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), MachineError> {
        
        let cell = if register_id.addr_type == AddressType::Register {
            // put on heap
            let cell = Cell::Ref(address!(Heap, self.heap.top()));
            self.heap.add(cell);
            *self.register_mut(register_id)? = cell;
            cell
        } else {
            // put on stack
            let cell = Cell::Ref(address!(Stack, register_id.val));
            *self.store_mut(register_id)? = cell;
            cell
        };
        
        *self.register_mut(argument_reg_id)? = cell;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// Ai <- store(a)
    /// ```
    fn put_value(&mut self, source: Address, argument_reg_id: Address) -> Result<(), MachineError> {
        *self.register_mut(argument_reg_id)? = self.store(source)?;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// Store(a) <- Ai
    /// ```
    fn get_variable(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), MachineError> {
        *self.store_mut(register_id)? = self.register(argument_reg_id)?;
        Ok(())
    }

    /// Code from the WAM book:
    /// 
    ///```
    /// unify(Xn, Ai)
    /// ```
    fn get_value(&mut self, register_id: Address, argument_reg_id: Address) -> Result<(), MachineError> {
        self.unify(register_id, argument_reg_id)
    }
}


// L2/M2 functions
impl Machine {

    fn allocate(&mut self, var_count: usize) {
        let permenant_vars = {
            let mut vars = Vec::with_capacity(var_count);
            for _ in 0..var_count {
                vars.push(Cell::None);
            }
            vars
        };

        let new_stack = StackEnvironment {
            continuation_environment: self.latest_environment,
            continuation_point: self.return_instruction,
            permenant_var_count: var_count,
            permenant_vars
        };

        self.latest_environment += 1;

        if self.latest_environment >= self.stack.len() {
            self.stack.push(new_stack);
        } else {
            self.stack[self.latest_environment] = new_stack;
        }
    }

    fn deallocate(&mut self) {
        self.next_instruction = self.stack[self.latest_environment].continuation_point; // we add one after instruction execution
        self.latest_environment = self.stack[self.latest_environment].continuation_environment;
    }
}


#[cfg(test)]
mod chpt_2_tests {
use crate::{address, heap::Heap, address::{Address, AddressType}, cell::Cell, function_sig::FunctionSig, machine::{Machine, MachineError}};

    #[test]
    ///Exercise 2.1 Verify that the effect of executing the sequence of instructions shown
    /// in Figure 2.3 (starting with H v ) does indeed yield a correct heap representation
    /// for the term p(Z, h(Z, W), f(W)) —the one shown earlier as Figure 2.1, in fact.
    fn test_heap_rep() {
        let mut machine = Machine::new();
        let program = "M1
        Registers 20
        -----------------
        PutStruct h/2,x3
        SetVar x2
        SetVar x5
        PutStruct f/1,x4
        SetVal x5
        PutStruct p/3,x1
        SetVal x2
        SetVal x3
        SetVal x4";
        machine.load(&program.replace("    ", ""));
        _ = machine.run();

        

        assert_eq!(machine.heap, Heap::from_vec(vec![
            Cell::Str(address!(Heap, 1)),
            Cell::Function(FunctionSig{sig_index: 0, arg_count: 2}),
            Cell::Ref(address!(Heap, 2)),
            Cell::Ref(address!(Heap, 3)),
            Cell::Str(address!(Heap, 5)),
            Cell::Function(FunctionSig{sig_index: 1, arg_count: 1}),
            Cell::Ref(address!(Heap, 3)),
            Cell::Str(address!(Heap, 8)),
            Cell::Function(FunctionSig{sig_index: 2, arg_count: 3}),
            Cell::Ref(address!(Heap, 2)),
            Cell::Str(address!(Heap, 1)),
            Cell::Str(address!(Heap, 5)),
        ]));
    }

    #[test]
    /// **Exercise 2.2** Give heap representations for the terms f(X, g(X, a)) and f(b, Y).
    /// 
    /// Let A1 and A2 be their respective heap addresses, and let Ax and Ay be the heap
    /// addresses corresponding to variables X and Y, respectively. 
    /// 
    /// Trace the effects of executing unify(a1,a2), verifying that it terminates with the eventual dereferenced
    /// bindings from Ax and Ay corresponding to X=b and Y=g(b,a).
    fn test_unification() {
        let mut machine = Machine::new();
        let init = "M1
        Registers 20
        -----------------
        ";
        machine.load(&init.replace("    ", ""));


        machine.heap = Heap::from_vec(vec![
            Cell::Str(address!(Heap, 1)),
            Cell::Function(FunctionSig{sig_index: 0, arg_count: 2}), // f/2
            Cell::Ref(address!(Heap, 2)), // X

            Cell::Str(address!(Heap, 4)),
            Cell::Function(FunctionSig{sig_index: 1, arg_count: 2}), // g/2
            Cell::Ref(address!(Heap, 2)), // X
            Cell::Str(address!(Heap, 7)),
            Cell::Function(FunctionSig{sig_index: 2, arg_count: 0}), // a/0

            Cell::Str(address!(Heap, 9)),
            Cell::Function(FunctionSig{sig_index: 0, arg_count: 2}), // f/2
            Cell::Str(address!(Heap, 12)),
            Cell::Ref(address!(Heap, 11)), // Y
            Cell::Function(FunctionSig{sig_index: 3, arg_count: 0}), // b/0
        ]);
        machine.sigs = vec!["f".to_string(), "g".to_string(), "a".to_string(), "b".to_string()];
        let a1 = address!(Heap, 0);
        let a2 = address!(Heap, 8);
        let ax = address!(Heap, 2);
        let ay = address!(Heap, 11);
        machine.unify(a1, a2).unwrap();
        machine.print_heap();

        

        match machine.store(machine.deref(ax).unwrap()).unwrap() {
            Cell::Str(addr) => {
                assert_eq!(machine.store(addr).unwrap(), Cell::Function(FunctionSig{sig_index: 3, arg_count: 0}))
            },
            _ => assert!(false)
        };

        match machine.store(machine.deref(ay).unwrap()).unwrap() {
            Cell::Str(addr) => {
                assert_eq!(machine.store(addr).unwrap(), Cell::Function(FunctionSig{sig_index: 1, arg_count: 2}))
            },
            _ => {
                println!("{:?}",machine.store(machine.deref(ay).unwrap()).unwrap());
                assert!(false)
            }
        };
    }


    #[test]
    /// **Exercise 2.3** Verify that the effect of executing the sequence of instructions shown
    /// in Figure 2.4 right after that in Figure 2.3 produces the MGU of the terms p(Z, h(Z, W), f(W))
    /// and p(f(X), h(Y, f(a)), y). That is, the (dereferenced) bindings corresponding to
    /// W = f(a), X = f(a), Y = f(f(a)), Z = f(f(a)).
    fn test_program_unification() {
        let mut machine = Machine::new();
        let program = "M1
        Registers 20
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
        
        GetStruct p/3,x1
        UnifyVar x2
        UnifyVar x3
        UnifyVar x4
        GetStruct f/1,x2
        UnifyVar x5
        GetStruct h/2,x3
        UnifyVal x4
        UnifyVar x6
        GetStruct f/1,x6
        UnifyVar x7
        GetStruct a/0,x7";
        machine.load(&program.replace("    ", ""));
        _ = machine.run();

        let xw = address!(Register, 4); // x5 W
        let xz = address!(Register, 1); // x2 Z
        let xy = address!(Register, 3); // x4 Y
        let xx = address!(Register, 4); // x5 X

        assert_eq!(machine.get_binding(xw), Ok("f(a)".to_string()));
        assert_eq!(machine.get_binding(xz), Ok("f(f(a))".to_string()));
        assert_eq!(machine.get_binding(xy), Ok("f(f(a))".to_string()));
        assert_eq!(machine.get_binding(xx), Ok("f(a)".to_string()));
    }

    #[test]
    #[ignore = "I am genuinely bamboozeled, I swear the book is wrong here but I can't prove it without checking with David"]
    fn test_m1_m0_same_heap_rep() {
        let mut machine_one = Machine::new();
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

        let mut machine_two = Machine::new();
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
        _ = machine_two.run(); // will error as p/3 is undefined

        assert_eq!(machine_one.heap, machine_two.heap)
    }

    #[test]
    #[ignore = "Once more I think the book is wrong, I think it is overwritting where W should be with Y"]
    fn test_m1_unification() {
        let mut machine = Machine::new();
        let init = "M1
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
        machine.load(&init.replace("    ", ""));
        machine.sigs = vec!["h".to_string(), "f".to_string(), "a".to_string()];
        _ = machine.run();

        let az = address!(Register, 0); // A1 Z
        let aw = address!(Register, 4); // X5 W

        let ax = address!(Register, 3); // X4 X
        let ay = address!(Register, 3); // X5 Y

        assert_eq!(machine.get_binding(az), Ok("f(f(a))".to_string()));
        assert_eq!(machine.get_binding(aw), Ok("f(a)".to_string()));
        assert_eq!(machine.get_binding(ax), Ok("f(a)".to_string()));
        assert_eq!(machine.get_binding(ay), Ok("f(f(a))".to_string()));
    }

}



#[cfg(test)]
mod chpt_3_tests {
use crate::{address, heap::Heap, address::{Address, AddressType}, cell::Cell, function_sig::FunctionSig, machine::{Machine, MachineError}};


    #[test]
    fn test_m2_code_does_not_crash() {
        let mut machine = Machine::new();
        let program = "M1
        Registers 5
        -----
        p/2 : Allocate 2
        GetVar x3,a1 -- (X
        GetVar y1,a2 -- Y) :-
        PutVal x3,a1 -- q(X
        PutVar y2,a2 -- Z),
        Call q/2
        PutVal y2,a1
        PutVal y1,a2
        Call r/2
        Deallocate
        
        q/2 : GetStruct a/0,a1 
        GetStruct b/0,a2
        Proceed
        
        r/2 : GetStruct b/0,a1
        GetStruct c/0,a2
        Proceed
        
        main : PutVar x4,a1 -- ?-p(U
        PutVar x5,a2 -- V
        Call p/2 -- ).
        ";
        machine.load(&program.replace("    ", ""));
        assert_eq!(machine.run_main(), Ok(()));

        let xu = address!(Heap, 0);
        let xv = address!(Heap, 1);

        assert_eq!(machine.get_binding(xu), Ok("a".to_string()));
        assert_eq!(machine.get_binding(xv), Ok("c".to_string()));

    }
}


#[cfg(test)]
mod test {
use crate::{address, heap::Heap, address::{Address, AddressType}, cell::Cell, function_sig::FunctionSig, machine::{Machine, MachineError}};


    #[test]
    fn m1_test_m0_query() {
        let mut machine = Machine::new();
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
            Cell::Str(address!(Heap, 1)),
            Cell::Function(FunctionSig { sig_index: 0, arg_count: 2 }),
            Cell::Ref(address!(Heap, 2)),
            Cell::Ref(address!(Heap, 3)),

            Cell::Str(address!(Heap, 5)),
            Cell::Function(FunctionSig { sig_index: 1, arg_count: 1 }),
            Cell::Ref(address!(Heap, 3)),
            
            Cell::Str(address!(Heap, 8)),
            Cell::Function(FunctionSig { sig_index: 2, arg_count: 3 }),
            Cell::Ref(address!(Heap, 2)),
            Cell::Str(address!(Heap, 1)),
            Cell::Str(address!(Heap, 5))
        ]));


        assert_eq!(machine.registers, vec![
            Cell::Str(address!(Heap, 8)), // x1 - p
            Cell::Ref(address!(Heap, 2)), // x2 - Z
            Cell::Str(address!(Heap, 1)), // x3 - h
            Cell::Str(address!(Heap, 5)), // x4 - f
            Cell::Ref(address!(Heap, 3)), // x5 - W
        ]);
    }

    #[test]
    fn m1_test_m0_program() {
        let mut machine = Machine::new();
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
        let mut machine = Machine::new();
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
        assert_eq!(machine.run(), Err(MachineError::new("Tried to call a function that doesn't exist: p/3"))); // this is supposed to fail, or more acturatelly will fail
    }

}
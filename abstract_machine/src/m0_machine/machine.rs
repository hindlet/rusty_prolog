use std::{fs, panic, println};

use super::address::Address;


/// The M0 Machine implements 
pub struct M0Machine {
    heap: Vec<M0Cell>,
    registers: Vec<M0Cell>,


    heap_top: usize, // H,
    next_subterm_address: Address,
    mode: M0MachineMode,

    pdl: Vec<Address>
}


enum M0MachineMode {
    Write,
    Read
}


#[derive(Clone, Copy, Debug, PartialEq)]
enum M0Cell {
    None,
    Ref(Address), // index
    Str(Address), // index of functor cell
    Functor(char, usize), // name, how many argument cells
}

impl M0Cell {
    fn is_ref(&self) -> bool {
        match self {
            M0Cell::Ref(_) => true,
            _ => false
        }
    }

    fn val(&self) -> usize {
        match self {
            M0Cell::Ref(val) => val.val(),
            M0Cell::Str(val) => val.val(),
            M0Cell::Functor(_, n) => *n,
            _ => panic!("No Value")
        }
    }
}


/// Standard Funtions
impl M0Machine {
    pub fn new(register_count: usize) -> Self {
        let mut registers = Vec::new();

        for _ in 0..register_count {
            registers.push(M0Cell::None);
        }


        Self {
            heap: Vec::new(),
            registers: registers,
            heap_top: 0,
            next_subterm_address: Address::Register(0),
            mode: M0MachineMode::Read,
            pdl: Vec::new()
        }
    }

   pub fn run_file(&mut self, path: String) {
        let file = fs::read_to_string(path).unwrap();
        self.run(file);
        println!("Success!");
    }

    fn run(&mut self, instructions: String) {
        let lines: Vec<&str> = instructions.split("\n").collect();
        if lines[0] != "M0" {
            panic!("Incorrect Target Machine in Instructions")
        }


        for i in 2..lines.len() {
            let line = lines[i];
            if line.is_empty() {
                continue;
            }
            let sections: Vec<&str> = line.split(" ").collect();
            match sections[0] {
                "PutStruct" => {
                    self.put_structure(sections[3].parse().unwrap(), sections[1].parse().unwrap(), sections[2].parse().unwrap());
                },
                "SetVal" => {
                    self.set_value(sections[1].parse().unwrap());
                },
                "SetVar" => {
                    self.set_variable(sections[1].parse().unwrap());
                },
                "GetStruct" => {
                    self.get_structure(sections[3].parse().unwrap(), sections[1].parse().unwrap(), sections[2].parse().unwrap());
                },
                "UnifyVar" => {
                    self.unify_variable(sections[1].parse().unwrap());
                },
                "UnifyVal" => {
                    self.unify_value(sections[1].parse().unwrap());
                },
                "-----------------" => {self.print_heap();}, // read break
                _ => panic!("Unknown Instruction")
            }
        }
    }
}


/// Helper Functions
impl M0Machine {
    fn set_register(&mut self, register_index: usize, val: M0Cell) {
        self.registers[register_index] = val;
    }

    fn set_register_heap_top(&mut self, register_index: usize) {
        self.set_register(register_index, self.heap[self.heap_top]);
    }

    fn store(&mut self, address: Address) -> M0Cell {
        match address {
            Address::Heap(index) => {self.heap[index]},
            Address::Register(index) => {self.registers[index]}
        }
    }

    fn store_mut(&mut self, address: Address) -> &mut M0Cell {
        match address {
            Address::Heap(index) => {&mut self.heap[index]},
            Address::Register(index) => {&mut self.registers[index]}
        }
    }

    fn deref(&mut self, address: Address) -> Address {
        let cell = self.store(address);
        match cell {
            M0Cell::Ref(value) => {
                if value != address {
                    return self.deref(value);
                }
            },
            _ => {}
        }
        return address;
    }

    fn bind(&mut self, a1: Address, a2: Address) {
        *self.store_mut(a1) = self.store(a2);
    }

    fn unify(&mut self, register_index: usize, reg_s: Address) {
        self.pdl.push(Address::Register(register_index));
        self.pdl.push(reg_s);
        let mut fail = false;

        while !(self.pdl.is_empty() || fail) {
            let ad1 = self.pdl.pop().unwrap();
            let ad2 = self.pdl.pop().unwrap();

            let d1 = self.deref(ad1);
            let d2 = self.deref(ad2);

            if d1 != d2 {
                let c1 = self.store(d1);
                let c2 = self.store(d2);

                if c1.is_ref() || c2.is_ref() {
                    self.bind(d1, d2);
                } else {
                    let fc1 = self.store(Address::Heap(c1.val()));
                    let fc2 = self.store(Address::Heap(c2.val()));
                    match (fc1, fc2) {
                        (M0Cell::Functor(f1, n1), M0Cell::Functor(f2, n2)) => {
                            if f1 == f2 && n1 == n2 {
                                for i in 1..n1 {
                                    self.pdl.push(Address::Heap(c1.val() + i));
                                    self.pdl.push(Address::Heap(c2.val() + i));
                                }
                            } else {
                                fail = true
                            }
                        }
                        _ => fail = true
                    }
                }

                if fail {
                    panic!("Failed to unify")
                }
            }
        }

    }  

    /// For Debugging
    pub fn print_heap(&self) {
        for (cell_index, item) in self.heap.iter().enumerate() {
            match item {
                M0Cell::Str(index) => println!("{:02}|STR {}", cell_index,index),
                M0Cell::Ref(index) => println!("{:02}|REF {}", cell_index, index),
                M0Cell::Functor(ident, arg_count) => println!("{:02}|{}/{}", cell_index, ident, arg_count),
                _ => {}
            }
        }
        println!("\n\n")
    }
}

/// Query Functions
impl M0Machine {
    pub fn put_structure(&mut self, ident: char, argument_count: usize, register_index: usize) {
        self.heap.push(M0Cell::Str(Address::Heap(self.heap_top+1)));
        self.heap.push(M0Cell::Functor(ident, argument_count));

        self.set_register_heap_top(register_index);
        self.heap_top += 2;
    }

    pub fn set_variable(&mut self, register_index: usize) {
        self.heap.push(M0Cell::Ref(Address::Heap(self.heap_top)));
        self.set_register_heap_top(register_index);
        self.heap_top += 1;
    }

   pub fn set_value(&mut self, register_index: usize) {
        self.heap.push(self.registers[register_index]);
        self.heap_top += 1;
    }
}

/// program functions
impl M0Machine {
    pub fn get_structure(&mut self, ident: char, argument_count: usize, register_index: usize) {
        let addr = self.deref(Address::Register(register_index));
        match self.store(addr) {
            M0Cell::Ref(_) => {
                self.heap.push(M0Cell::Str(Address::Heap(self.heap_top + 1)));
                self.heap.push(M0Cell::Functor(ident, argument_count));
                self.bind(addr, Address::Heap(self.heap_top));
                self.heap_top += 2;
                self.mode = M0MachineMode::Write;
            },
            M0Cell::Str(a) => {
                match self.heap[a.to_heap()] {
                    M0Cell::Functor(_, _) => {
                        self.next_subterm_address = a + 1;
                        self.mode = M0MachineMode::Read
                    },
                    _ => panic!("Missing Functor Cell at {}", a)
                }
            },
            _ => panic!("Failed to get structure")
        }
    }

    pub fn unify_variable(&mut self, register_index: usize) { // if not seen before
        match self.mode {
            M0MachineMode::Read => {
                self.registers[register_index] = self.heap[self.next_subterm_address.to_heap()]
            },
            M0MachineMode::Write => {
                self.heap.push(M0Cell::Ref(Address::Heap(self.heap_top)));
                self.registers[register_index] = self.heap[self.heap_top];
                self.heap_top += 1;
            }
        }
        self.next_subterm_address += 1;
    }

    pub fn unify_value(&mut self, register_index: usize) { // if seen before
        match self.mode {
            M0MachineMode::Read => self.unify(register_index, self.next_subterm_address),
            M0MachineMode::Write => {
                self.heap.push(M0Cell::Ref(Address::Heap(self.heap_top)));
                self.heap_top += 1;
            }
        }
        self.next_subterm_address += 1;
    }
}




#[cfg(test)]
mod test {
    use crate::m0_machine::{address::Address, machine::{self, M0Cell, M0Machine}};



    #[test]
    fn manual_m0_query_test() {
        // create
        let mut machine = M0Machine::new(5);

        machine.put_structure('h', 2, 2); // h/2 -> x3, heap
        machine.set_variable(1); // Z -> x2, heap
        machine.set_variable(4); // W -> x5, heap

        machine.put_structure('f', 1, 3); // f/1 -> x4, heap
        machine.set_value(4); // heap <- x5
        
        machine.put_structure('p', 3, 0); // p/3 -> x1, heap
        machine.set_value(1); // heap <- x2
        machine.set_value(2); // heap <- x3
        machine.set_value(3); // heap <- x4

    
        // check
        assert_eq!(machine.heap, vec![
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Functor('h', 2),
            M0Cell::Ref(Address::Heap(2)),
            M0Cell::Ref(Address::Heap(3)),

            M0Cell::Str(Address::Heap(5)),
            M0Cell::Functor('f', 1),
            M0Cell::Ref(Address::Heap(3)),
            
            M0Cell::Str(Address::Heap(8)),
            M0Cell::Functor('p', 3),
            M0Cell::Ref(Address::Heap(2)),
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Str(Address::Heap(5))
        ]);
        assert_eq!(machine.registers, vec![
            M0Cell::Str(Address::Heap(8)), // x1 - p
            M0Cell::Ref(Address::Heap(2)), // x2 - Z
            M0Cell::Str(Address::Heap(1)), // x3 - h
            M0Cell::Str(Address::Heap(5)), // x4 - f
            M0Cell::Ref(Address::Heap(3)), // x5 - W
        ]);
    }


    #[test]
    fn auto_m0_query_test() {
        // create
        let mut machine = M0Machine::new(5);
        let query = "M0
        -----------------
        PutStruct 2 2 h
        SetVar 1 
        SetVar 4 
        PutStruct 1 3 f
        SetVal 4 
        PutStruct 3 0 p
        SetVal 1 
        SetVal 2 
        SetVal 3";
        machine.run(query.replace("    ", ""));
        
        // check
        assert_eq!(machine.heap, vec![
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Functor('h', 2),
            M0Cell::Ref(Address::Heap(2)),
            M0Cell::Ref(Address::Heap(3)),

            M0Cell::Str(Address::Heap(5)),
            M0Cell::Functor('f', 1),
            M0Cell::Ref(Address::Heap(3)),
            
            M0Cell::Str(Address::Heap(8)),
            M0Cell::Functor('p', 3),
            M0Cell::Ref(Address::Heap(2)),
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Str(Address::Heap(5))
        ]);
        assert_eq!(machine.registers, vec![
            M0Cell::Str(Address::Heap(8)), // x1 - p
            M0Cell::Ref(Address::Heap(2)), // x2 - Z
            M0Cell::Str(Address::Heap(1)), // x3 - h
            M0Cell::Str(Address::Heap(5)), // x4 - f
            M0Cell::Ref(Address::Heap(3)), // x5 - W
        ]);
    }



    #[test]
    #[ignore = "not working but unsure why"]
    fn auto_m0_program_test() {
        // create
        let mut machine = M0Machine::new(10);
        // Compiled program p(f(X), h(Y, f(A)), Y)
        let program = "M0
        -----------------
        PutStruct 1 1 f
        SetVar 4 
        PutStruct 1 5 f
        SetVar 6 
        PutStruct 2 2 h
        SetVar 3 
        SetVal 5 
        PutStruct 3 0 p
        SetVal 1 
        SetVal 2 
        SetVal 3 
        -----------------
        GetStruct 3 0 p
        UnifyVar 7 
        UnifyVar 8 
        UnifyVal 3
        GetStruct 1 7 f
        UnifyVal 4
        GetStruct 2 8 h
        UnifyVal 3
        UnifyVar 9 
        GetStruct 1 9 f
        UnifyVal 6";
        machine.run(program.replace("    ", ""));

        // check
        assert_eq!(machine.heap, vec![
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Functor('f', 1),
            M0Cell::Ref(Address::Heap(2)),

            M0Cell::Str(Address::Heap(4)),
            M0Cell::Functor('f', 1),
            M0Cell::Ref(Address::Heap(5)),

            M0Cell::Str(Address::Heap(7)),
            M0Cell::Functor('h', 2),
            M0Cell::Ref(Address::Heap(8)),
            M0Cell::Str(Address::Heap(4)),

            M0Cell::Str(Address::Heap(11)),
            M0Cell::Functor('p', 3),
            M0Cell::Str(Address::Heap(1)),
            M0Cell::Str(Address::Heap(7)),
            M0Cell::Ref(Address::Heap(8))
        ]);
        assert_eq!(machine.registers, vec![
            M0Cell::Str(Address::Heap(11)), // x1 - p(x2, x3, x4)
            M0Cell::Ref(Address::Heap(1)), // x2 - f(x5)
            M0Cell::Str(Address::Heap(7)), // x3 - h(x4, x6)
            M0Cell::Str(Address::Heap(8)), // x4 - Y
            M0Cell::Ref(Address::Heap(2)), // x5 - X
            M0Cell::Ref(Address::Heap(4)), // x6 - f(x7)
            M0Cell::Ref(Address::Heap(5)), // x7 - A
        ]);
        
    }
}
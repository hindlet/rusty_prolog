use crate::m1_machine::machine::M1Machine;

mod address;
mod cell;
mod machine;
mod instruction;
mod function_sig;
mod heap;


/*
The M1 machine extends M0, I mostly treated it as an opportunity to refine what I had made in M0
*/



pub fn m1_machine_test_one() {
    let mut machine = M1Machine::new();

    machine.run_file("global_assets/m1_query_manual.txt".to_string());

    // machine.print_heap();
}
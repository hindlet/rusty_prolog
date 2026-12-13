mod address;
mod machine;
use machine::M0Machine;



pub fn auto_m0_machine_test_two() {
    let mut machine = M0Machine::new(20);

    machine.run_file("assets/m0_program.txt".to_string());
}



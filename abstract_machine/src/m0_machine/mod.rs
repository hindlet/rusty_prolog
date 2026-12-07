mod address;
mod machine;
use machine::M0Machine;



/// manual compilation of a query ?-p(Z, h(Z, W), f(W)).
pub fn m0_machine_test_one() {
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

    machine.print_heap();
}

/// reading from query compiled file
pub fn auto_m0_machine_test_one() {
    let mut machine = M0Machine::new(5);

    machine.run_file("assets/m0_query.txt".to_string());

    // machine.print_heap();
}

pub fn auto_m0_machine_test_two() {
    let mut machine = M0Machine::new(20);

    machine.run_file("assets/m0_program.txt".to_string());
}


/// manual compilation of a program p(f(X), h(Y, f(a), Y)).
pub fn m0_machine_test_two() {
    let mut machine = M0Machine::new(7);

    machine.get_structure('p', 3, 0); // x1 = p(
    machine.unify_variable(1); // x2
    machine.unify_variable(2); // x3
    machine.unify_variable(3); // Y)

    machine.get_structure('f', 1, 1); // x2 = f(
    machine.unify_variable(4); // x5)

    machine.get_structure('h', 2, 2); // x3 = h(
    machine.unify_value(3); // Y
    machine.unify_variable(5); // x6)

    machine.get_structure('f', 1, 5); // x6 = f(
    machine.unify_variable(6); // x7)

    machine.get_structure('a', 0, 6); // x7 = a()
}


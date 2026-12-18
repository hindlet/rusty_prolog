use std::str::FromStr;

use crate::m1_machine::{address::{M1Address, M1AddressType}, function_sig::FunctionSig};


/// for readability and clarity
type Address = M1Address;
type RegisterAddress = M1Address;
type ArgumentAddress = M1Address;
type HeapAddress = M1Address;


#[derive(PartialEq, Clone, Debug)]
enum M1MachineInstruction {
    PutStruct(FunctionSig, RegisterAddress),
    SetVar(RegisterAddress),
    SetVal(RegisterAddress),

    GetStruct(FunctionSig, RegisterAddress),
    UnifyVar(RegisterAddress),
    UnifyVal(RegisterAddress),


    Call,
    Proceed, // DELTARUNE REFERENCE ??!?!?!?!

    PutVar(RegisterAddress, ArgumentAddress),
    PutVal(RegisterAddress, ArgumentAddress),
    GetVar(RegisterAddress, ArgumentAddress),
    GetVal(RegisterAddress, ArgumentAddress),
}

impl M1MachineInstruction {
    pub fn text_to_instructions(text: Vec<&str>) -> Vec<M1MachineInstruction>{
        let mut instructions = Vec::new();

        for line in text {
            let instruction_line = line
                .trim()
                .replace("\t", "");

            let instruction: Vec<&str> = instruction_line.trim().split(" ").collect();

            let instruction = match instruction[0] {
                // "PutStruct" | "GetStruct" => {
                //     let args: Vec<&str> = instruction[1].split(",").collect();

                // },
                "SetVar" | "SetVal" | "UnifyVar" | "UnifyVal" => {
                    let address = RegisterAddress::from_str(instruction[1]).unwrap();
                    if address.addr_type != M1AddressType::Register {
                        panic!("Incorrect Address type in instruction {}", instruction_line);
                    }

                    match instruction[0] {
                        "SetVar" => M1MachineInstruction::SetVar(address),
                        "SetVal" => M1MachineInstruction::SetVal(address),
                        "UnifyVar" => M1MachineInstruction::UnifyVar(address),
                        "UnifyVal" => M1MachineInstruction::UnifyVal(address),
                        _ => panic!("This is literally impossible")
                    }
                },

                "Call" => M1MachineInstruction::Call,
                "Proceed" => M1MachineInstruction::Proceed,

                "PutVar" | "PutVal" | "GetVar" | "GetVal" => {
                    let args: Vec<&str> = instruction[1].split(",").collect();
                    if args.len() != 2 {panic!("Incorrect argument count for instruction {}", instruction_line)}

                    let reg_address = RegisterAddress::from_str(args[0]).unwrap();
                    if reg_address.addr_type != M1AddressType::Register {
                        panic!("Incorrect Address type in instruction {}", instruction_line);
                    }
                    let arg_address = ArgumentAddress::from_str(args[1]).unwrap();
                    if arg_address.addr_type != M1AddressType::Argument {
                        panic!("Incorrect Address type in instruction {}", instruction_line);
                    }

                    match instruction[0] {
                        "PutVar" => M1MachineInstruction::PutVar(reg_address, arg_address),
                        "PutVal" => M1MachineInstruction::PutVal(reg_address, arg_address),
                        "GetVar" => M1MachineInstruction::GetVar(reg_address, arg_address),
                        "GetVal" => M1MachineInstruction::GetVal(reg_address, arg_address),
                        _ => panic!("This is literally impossible")
                    }
                },


                _ => panic!("Unrecognised Instruction {}", instruction[0])
            };
            instructions.push(instruction);
        }

        
        instructions
    }
}


#[cfg(test)]
mod test {
    use crate::{address, m1_machine::{address::{M1Address, M1AddressType}, function_sig::FunctionSig, m1_machine_instruction::M1MachineInstruction}};



    #[test]
    fn test_all_instructions() {
        let instructions = vec![
            // ("PutStruct f/1,X1", M1MachineInstruction::PutStruct(FunctionSig, ())),
            ("SetVar X1", M1MachineInstruction::SetVar(address!(Register, 1))),
            ("SetVal X1", M1MachineInstruction::SetVal(address!(Register, 1))),

            // ("GetStruct f/1,X1", ),
            ("UnifyVar X1", M1MachineInstruction::UnifyVar(address!(Register, 1))),
            ("UnifyVal X1", M1MachineInstruction::UnifyVal(address!(Register, 1))),

            ("Call", M1MachineInstruction::Call),
            ("Proceed", M1MachineInstruction::Proceed),

            ("PutVar X1,A1", M1MachineInstruction::PutVar(address!(Register, 1), address!(Argument, 1))),
            ("PutVal X1,A1", M1MachineInstruction::PutVal(address!(Register, 1), address!(Argument, 1))),
            ("GetVar X1,A1", M1MachineInstruction::GetVar(address!(Register, 1), address!(Argument, 1))),
            ("GetVal X1,A1", M1MachineInstruction::GetVal(address!(Register, 1), address!(Argument, 1)))
        ];

        for (instruction_str, exp_result) in instructions {
            assert_eq!(M1MachineInstruction::text_to_instructions(vec![instruction_str])[0], exp_result)
        }
    }

    // #[test]
    // fn test_series_of_instructions() {
    //     let instru
    // }
}
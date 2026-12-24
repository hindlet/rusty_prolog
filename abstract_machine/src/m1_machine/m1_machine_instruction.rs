use std::{collections::HashMap, str::FromStr};

use crate::m1_machine::{address::{M1Address, M1AddressType::{self, Register}}, function_sig::FunctionSig};

/// for readability and clarity
type RegisterAddress = M1Address;
type ArgumentAddress = M1Address;


#[derive(PartialEq, Clone, Debug)]
pub enum M1MachineInstruction {
    PutStruct(FunctionSig, RegisterAddress),
    SetVar(RegisterAddress),
    SetVal(RegisterAddress),

    GetStruct(FunctionSig, RegisterAddress),
    UnifyVar(RegisterAddress),
    UnifyVal(RegisterAddress),


    Call(String),
    Proceed, // DELTARUNE REFERENCE ??!?!?!?!

    PutVar(RegisterAddress, ArgumentAddress),
    PutVal(RegisterAddress, ArgumentAddress),
    GetVar(RegisterAddress, ArgumentAddress),
    GetVal(RegisterAddress, ArgumentAddress),

    None
}

fn get_index(vec: &mut Vec<String>, search: &str) -> usize {
    for (i, item) in vec.iter().enumerate() {
        if item == search {
            return i
        }
    }

    vec.push(search.to_string());
    vec.len() - 1
}

impl M1MachineInstruction {
    pub fn text_to_instructions(text: Vec<&str>) -> (Vec<M1MachineInstruction>, Vec<String>, HashMap<String, usize>) {
        let mut instructions = Vec::new();
        let mut function_sig_map: HashMap<String, usize> = HashMap::new();
        let mut function_sigs = Vec::new();

        let reg = (Register, Some(false));
        let arg = (Register, Some(true));
        let reg_or_arg = (Register, None);

        for (i, line) in text.iter().enumerate() {
            let instruction_line = line
                .trim()
                .replace("\t", "");

            if instruction_line.is_empty() {
                continue;
            }

            let instruction = {
                let parts: Vec<&str> = instruction_line.split(" : ").collect();
                if parts.len() == 2 {
                    function_sig_map.insert(parts[0].to_string(), i);
                    parts[1]
                } else {parts[0]}
            };

            let instruction: Vec<&str> = instruction.trim().split(" ").collect();
            let args = if instruction.len() >= 2 {
                instruction[1].split(",").collect()
            } else {vec![]};

            

            // println!("{:?} :: {:?}", instruction_line, instruction);

            let instruction = match instruction[0] {
                "PutStruct" => {
                    let parts: Vec<&str> = args[0].split("/").collect();
                    if parts.len() != 2 {
                        panic!("PutStruct requires a function signature: \"<name>/<arg_count>\"");
                    }
                    M1MachineInstruction::PutStruct(
                        FunctionSig {
                            sig_index: get_index(&mut function_sigs, parts[0]),
                            arg_count: usize::from_str(parts[1]).expect("PutStruct requires a function signature: \"<name>/<arg_count>\"")
                        },
                        Self::get_address_from_str(args[1], reg_or_arg).expect("PutStruct requires a register or argument address: \"X<index>\" or \"A<index>\""),
                    )
                },
                "GetStruct" => {
                    let parts: Vec<&str> = args[0].split("/").collect();
                    if parts.len() != 2 {
                        panic!("GetStruct requires a function signature: \"<name>/<arg_count>\"");
                    }
                    
                    M1MachineInstruction::GetStruct(
                        FunctionSig {
                            sig_index: get_index(&mut function_sigs, parts[0]),
                            arg_count: usize::from_str(parts[1]).expect("GetStruct requires a function signature: \"<name>/<arg_count>\"")
                        },
                        Self::get_address_from_str(args[1], reg_or_arg).expect("GetStruct requires a register or argument address: \"X<index>\" or \"A<index>\""),
                    )
                },
               

                "SetVar" => M1MachineInstruction::SetVar(Self::get_address_from_str(args[0], reg_or_arg).expect("SetVar requires a register or argument address: \"X<index>\" or \"A<index>\"")),
                "SetVal" => M1MachineInstruction::SetVal(Self::get_address_from_str(args[0], reg_or_arg).expect("SetVal requires a register or argument address: \"X<index>\" or \"A<index>\"")),
                "UnifyVar" => M1MachineInstruction::UnifyVar(Self::get_address_from_str(args[0], reg_or_arg).expect("UnifyVar requires a register or argument address: \"X<index>\" or \"A<index>\"")),
                "UnifyVal" => M1MachineInstruction::UnifyVal(Self::get_address_from_str(args[0], reg_or_arg).expect("UnifyVal requires a register or argument address: \"X<index>\" or \"A<index>\"")),

                "Call" => M1MachineInstruction::Call(args[0].to_string()),
                "Proceed" => M1MachineInstruction::Proceed,

                "PutVar" => M1MachineInstruction::PutVar(
                    Self::get_address_from_str(args[0], reg).expect("PutVar requires a register address: \"X<index>\""),
                    Self::get_address_from_str(args[1], arg).expect("PutVar requires an argument address: \"A<index>\"")
                ),
                "PutVal" => M1MachineInstruction::PutVal(
                    Self::get_address_from_str(args[0], reg).expect("PutVal requires a register address: \"X<index>\""),
                    Self::get_address_from_str(args[1], arg).expect("PutVal requires an argument address: \"A<index>\"")
                ),
                "GetVar" => M1MachineInstruction::GetVar(
                    Self::get_address_from_str(args[0], reg).expect("GetVar requires a register address: \"X<index>\""),
                    Self::get_address_from_str(args[1], arg).expect("GetVar requires an argument address: \"A<index>\"")
                ),
                "GetVal" => M1MachineInstruction::GetVal(
                    Self::get_address_from_str(args[0], reg).expect("GetVal requires a register address: \"X<index>\""),
                    Self::get_address_from_str(args[1], arg).expect("GetVal requires an argument address: \"A<index>\"")
                ),
                _ => panic!("Unrecognised Instruction {}", instruction[0])
            };
            instructions.push(instruction);
        }

        
        (instructions, function_sigs,  function_sig_map)
    }

    fn get_address_from_str(string: &str, required_type: (M1AddressType, Option<bool>)) -> Result<M1Address, String>{
        let (address, is_arg) = RegisterAddress::from_str(string).unwrap();
        if address.addr_type == required_type.0 {
            if let Some(check) = required_type.1 {
                if check == is_arg {
                    return Ok(address);
                }
            } else {
                return Ok(address);
            }
        }
        return Err(format!("Found type {:?}", (address.addr_type, is_arg)));
    }
}


#[cfg(test)]
mod test {
use crate::{address, m1_machine::{address::{M1Address, M1AddressType}, function_sig::FunctionSig, m1_machine_instruction::M1MachineInstruction}};



    #[test]
    fn test_all_instructions() {
        let instructions = vec![
            // ("PutStruct f/1,X1", M1MachineInstruction::PutStruct(FunctionSig, ())),
            ("SetVar X1", M1MachineInstruction::SetVar(address!(Register, 0))),
            ("SetVal X1", M1MachineInstruction::SetVal(address!(Register, 0))),

            // ("GetStruct f/1,X1", ),
            ("UnifyVar X1", M1MachineInstruction::UnifyVar(address!(Register, 0))),
            ("UnifyVal X1", M1MachineInstruction::UnifyVal(address!(Register, 0))),

            ("Call f/2", M1MachineInstruction::Call("f/2".to_string())),
            ("Proceed", M1MachineInstruction::Proceed),

            ("PutVar X1,A1", M1MachineInstruction::PutVar(address!(Register, 0), address!(Register, 0))),
            ("PutVal X1,A1", M1MachineInstruction::PutVal(address!(Register, 0), address!(Register, 0))),
            ("GetVar X1,A1", M1MachineInstruction::GetVar(address!(Register, 0), address!(Register, 0))),
            ("GetVal X1,A1", M1MachineInstruction::GetVal(address!(Register, 0), address!(Register, 0))),

            ("PutStruct f/2,X1", M1MachineInstruction::PutStruct(FunctionSig { sig_index: 0, arg_count: 2}, address!(Register, 0))),
            ("GetStruct f/2,X1", M1MachineInstruction::GetStruct(FunctionSig { sig_index: 0, arg_count: 2}, address!(Register, 0)))
        ];


        for (instruction_str, exp_result) in instructions {
            assert_eq!(M1MachineInstruction::text_to_instructions(vec![instruction_str]).0[0], exp_result)
        }
    }

    #[test]
    fn test_series_of_instructions() {
        let instructions = "SetVar X1
        SetVal X2
        PutStruct Gaming/2,X3
        Call Gaming/2
        Proceed
        GetStruct Beans/3,X4";
        assert_eq!(
            M1MachineInstruction::text_to_instructions(instructions.split("\n").collect()).0,
            vec![
                M1MachineInstruction::SetVar(address!(Register, 0)),
                M1MachineInstruction::SetVal(address!(Register, 1)),
                M1MachineInstruction::PutStruct(FunctionSig { sig_index: 0, arg_count: 2}, address!(Register, 2)),
                M1MachineInstruction::Call("Gaming/2".to_string()),
                M1MachineInstruction::Proceed,
                M1MachineInstruction::GetStruct(FunctionSig { sig_index: 1, arg_count: 3}, address!(Register, 3))
            ]
        )
    }
}
use crate::Bytecodeable;





pub enum Instruction<FunctionSig: Bytecodeable, RegisterAddress: Bytecodeable, ArgumentAddress: Bytecodeable> {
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

// impl<FunctionSig: Bytecodeable, RegisterAddress: Bytecodeable, ArgumentAddress: Bytecodeable> Instruction<FunctionSig, RegisterAddress, ArgumentAddress> {
//     fn to_bytes(&self) -> Vec<u8> {
//         match self {
//             Instruction::PutStruct(func, reg) => {
//                 let mut out = 
//                 vec![0x00, func.to_bytes(), reg.to]
//                 out.push(0x00);
//                 out.ap
//             },
//             Instruction::SetVar(reg) => {
//                 out.push(0x01);
//             },
//             Instruction::SetVal(reg) => {
//                 out.push(0x02);
//             },
//             Instruction::GetStruct(func, reg) => {
//                 out.push(0x03);
//             },
//             Instruction::UnifyVar(reg) => {
//                 out.push(0x04);
//             },
//             Instruction::UnifyVal(reg) => {
//                 out.push(0x05);
//             },
//             Instruction::Call => {
//                 out.push(0x06);
//             },
//             Instruction::Proceed => {
//                 out.push(0x07);
//             },
//             Instruction::PutVar(reg, arg) => {
//                 out.push(0x08);
//             },
//             Instruction::PutVal(reg, arg) => {
//                 out.push(0x09);
//             },
//             Instruction::GetVar(reg, arg) => {
//                 out.push(0x0a);
//             },
//             Instruction::GetVal(reg, arg) => {
//                 out.push(0x0b);
//             }
//         }
//     }
// }
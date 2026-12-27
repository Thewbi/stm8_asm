use std::collections::HashMap;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

use crate::asm_ast::asm_ast::ProgramElement::AsmAstFunctionElement;
use crate::asm_ast::asm_ast::ProgramElement::InlineAssemblyElement;
use crate::common::data_type;
use crate::common::struct_decl::StructDecl;
use crate::tacky::tacky::ValueElement;
use crate::tacky::tacky::UnaryOperator;
use crate::tacky::tacky::BinaryOperator;

use crate::common::data_type::DataType;

pub enum ProgramElement {
    AsmAstFunctionElement(AsmAstFunction),
    InlineAssemblyElement(InlineAssembly),
}

pub struct AsmAstProgram {
    pub name: String,
    pub functions: Vec::<ProgramElement>,
}

impl AsmAstProgram {
    pub fn new() -> AsmAstProgram {
        AsmAstProgram {
            name: String::from(""),
            functions: Vec::<ProgramElement>::new(),
        }
    }
}

pub struct InlineAssembly {
    pub code: String,
}

#[derive(Debug)]
pub struct AsmAstFunction {
    pub name: String,
    pub body: Vec::<Box<AsmAstInstruction>>,
    pub stack_frame_size: i32,
    pub return_type: Option<DataType>,
}

impl AsmAstFunction {
    pub fn new() -> AsmAstFunction {
        AsmAstFunction {
            name: String::from(""),
            body: Vec::<Box<AsmAstInstruction>>::new(),
            stack_frame_size: 0i32,
            return_type: Option::None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsmAstAssemblyType {

    // signed
    Byte,                   // byte,   8 bit
    Word,                   // short, 16 bit
    Doubleword,             // dword, 32 bit
    Quadword,               // qword, 64 bit

    // unsigned
    UnsignedByte,           // unsigned byte,   8 bit
    UnsignedWord,           // unsigned short, 16 bit
    UnsignedDoubleword,     // unsigned dword, 32 bit
    UnsignedQuadword,       // unsigned qword, 64 bit

    Float,                  // there is no unsigned float! only signed float, 32 bit, 4 byte
    Double,                 // there is no unsigned double! only signed double, 64 bit, 8 byte

    Struct(StructDecl),         // struct_decl

    Unknown
}

impl AsmAstAssemblyType {

    /// usage example:
    ///
    /// from_data_type(data_type, &self.type_system.borrow_mut()),
    pub fn from_data_type(data_type: &DataType, type_system: &HashMap::<String, DataType>) -> AsmAstAssemblyType
    {
        match data_type {

            DataType::DataTypeChar => {
                AsmAstAssemblyType::Byte // byte, 8 bit
            }
            DataType::DataTypeUnsignedChar => {
                AsmAstAssemblyType::UnsignedByte // byte, 8 bit
            }

            DataType::DataTypeShort => {
                AsmAstAssemblyType::Word // byte, 16 bit
            }
            DataType::DataTypeUnsignedShort => {
                AsmAstAssemblyType::UnsignedWord // byte, 16 bit
            }

            DataType::DataTypeInt => {
                AsmAstAssemblyType::Doubleword // dword, 32 bit
            }
            DataType::DataTypeUnsignedInt => {
                AsmAstAssemblyType::UnsignedDoubleword // dword, 32 bit
            }

            DataType::DataTypeLong => {
                AsmAstAssemblyType::Quadword // qword, 64 bit
            }
            DataType::DataTypeUnsignedLong => {
                AsmAstAssemblyType::UnsignedQuadword // qword, 64 bit
            }

            // floating point type
            DataType::DataTypeFloat => {
                AsmAstAssemblyType::Float // 32 bit
            }
            DataType::DataTypeDouble => {
                AsmAstAssemblyType::Double // 64 bit
            }

            DataType::DataTypeStruct(struct_decl) => {
                AsmAstAssemblyType::Struct(struct_decl.clone())
            }
            DataType::DataTypeArray(array_inner_data_type, length_option) => {
                // array parameters are the pointer (address, 8 byte on x64)
                // to the first element of the array
                AsmAstAssemblyType::Quadword
            }
            DataType::DataTypePointer(target_data_type) => {
                // array parameters are the pointer (address, 8 byte on x64)
                // to the first element of the array
                AsmAstAssemblyType::Quadword
            }
            DataType::DataTypeBool => {
                AsmAstAssemblyType::Byte // byte, 8 bit
            }

            DataType::DataTypeTypedeffed(target_data_type_as_string) => {
                let target_data_type = type_system.get(target_data_type_as_string).unwrap();
                AsmAstAssemblyType::from_data_type(&target_data_type, type_system)
            }

            _ => {
                unimplemented!("No implementation for {}", data_type);
            }
        }
    }

    pub fn get_size_in_bytes(&self) -> usize
    {
        match self {
            AsmAstAssemblyType::Byte => {
                1 // byte, 8 bit
            }
            AsmAstAssemblyType::UnsignedByte => {
                1 // byte, 8 bit
            }

            AsmAstAssemblyType::Word => {
                2 // byte, 16 bit
            }
            AsmAstAssemblyType::UnsignedWord => {
                2 // byte, 16 bit
            }

            AsmAstAssemblyType::Doubleword => {
                4 // dword, 32 bit
            }
            AsmAstAssemblyType::UnsignedDoubleword => {
                4 // dword, 32 bit
            }

            AsmAstAssemblyType::Quadword => {
                8 // qword, 64 bit
            }
            AsmAstAssemblyType::UnsignedQuadword => {
                8 // qword, 64 bit
            }

            AsmAstAssemblyType::Float => {
                4 // 32 bit
            }
            AsmAstAssemblyType::Double => {
                8 // 64 bit
            }

            // DataType::DataTypeStruct(struct_decl) => {
            //     // TODO: is this correct???
            //     AsmAstAssemblyType::Unknown
            // }
            // DataType::DataTypeArray(array_inner_data_type, length_option) => {
            //     // array parameters are the pointer (address, 8 byte on x64)
            //     // to the first element of the array
            //     AsmAstAssemblyType::Quadword
            // }
            // DataType::DataTypePointer(target_data_type) => {
            //     // array parameters are the pointer (address, 8 byte on x64)
            //     // to the first element of the array
            //     AsmAstAssemblyType::Quadword
            // }
            // DataType::DataTypeBool => {
            //     AsmAstAssemblyType::Byte // byte, 8 bit
            // }
            _ => {
                unimplemented!("No implementation for {:?}", self);
            }
        }
    }
}

// TODO: REMOVE because it is used with the unsafe keyword
static mut INSTRUCTION_ID: i32 = 0;

// Type for a intermediate ASM instruction.
// Intermediate means that this is not final MASM, TASM, FASM, GAS, ...
// but it is an abstract, intermediate assembly language
#[derive(Clone)]
pub struct AsmAstInstruction {
    pub(crate) id: i32,

    pub instruction_type: AsmAstInstructionType,
    pub unary_operator: AsmAstUnaryOperator,
    pub binary_operator: AsmAstBinaryOperator,
    pub src: AsmAstOperand,
    pub src_2: AsmAstOperand,
    pub dst: AsmAstOperand,
    pub identifier: String,
    pub comment: String,
    pub assembly_type: AsmAstAssemblyType,
    pub offset: AsmAstOperand,

    pub data_type: DataType,
    pub src_data_type: DataType,
    pub dst_data_type: DataType,

    pub prevent_fix: bool,
}

impl AsmAstInstruction {

    pub fn new() -> AsmAstInstruction {

        // TODO: REMOVE because it is used with the unsafe keyword
        unsafe { INSTRUCTION_ID = INSTRUCTION_ID + 1 };

        // DEBUG
        unsafe {
            // DEBUG
            if INSTRUCTION_ID == 6 {
                //println!("[AsmAstInstruction::new()] INSTRUCTION_ID finder!");
            }
        }

        AsmAstInstruction {
            // TODO: REMOVE because it is used with the unsafe keyword
            id: unsafe { INSTRUCTION_ID },

            instruction_type: AsmAstInstructionType::Ret,
            unary_operator: AsmAstUnaryOperator::Not,
            binary_operator: AsmAstBinaryOperator::Add,
            src: AsmAstOperand::new(),
            src_2: AsmAstOperand::new(),
            dst: AsmAstOperand::new(),
            identifier: String::new(),
            comment: String::new(),
            assembly_type: AsmAstAssemblyType::Unknown,
            offset: AsmAstOperand::new(),

            data_type: DataType::DataTypeUnknown,
            src_data_type: DataType::DataTypeUnknown,
            dst_data_type: DataType::DataTypeUnknown,

            prevent_fix: false,
        }
    }
}

#[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
#[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
impl fmt::Debug for AsmAstInstruction {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        let use_line_break = true;
        if use_line_break {
            write!(f, "AsmAstInstruction {{\n").expect("Write failed!");
            write!(f, "  id: '{}'\n", &self.id).expect("Write failed!");
            write!(f, "  instruction_type: '{:?}'\n", &self.instruction_type).expect("Write failed!");
            write!(f, "  unary_operator: {:?}\n", &self.unary_operator).expect("Write failed!");
            write!(f, "  binary_operator: {}\n", &self.binary_operator).expect("Write failed!");
            write!(f, "  src: {:?}\n", &self.src).expect("Write failed!");
            write!(f, "  src_2: {:?}\n", &self.src_2).expect("Write failed!");
            write!(f, "  dst: {:?}\n", &self.dst).expect("Write failed!");
            write!(f, "  identifier: {}\n", &self.identifier).expect("Write failed!");
            write!(f, "  comment: {}\n", &self.comment).expect("Write failed!");
            write!(f, "  data_type: {:?}\n", &self.data_type).expect("Write failed!");
            write!(f, "  assembly_type: {:?}\n", &self.assembly_type).expect("Write failed!");
            write!(f, "  src_data_type: {:?}\n", &self.src_data_type).expect("Write failed!");
            write!(f, "  dst_data_type: {:?}\n", &self.dst_data_type).expect("Write failed!");
            write!(f, "  offset: {:?}\n", &self.offset).expect("Write failed!");
            write!(f, "}}\n").expect("Write failed!");
        } else {
            write!(f, "AsmAstInstruction {{").expect("Write failed!");
            write!(f, "  id: '{}'", &self.id).expect("Write failed!");
            write!(f, "  instruction_type: '{:?}'", &self.instruction_type).expect("Write failed!");
            write!(f, "  unary_operator: {:?}", &self.unary_operator).expect("Write failed!");
            write!(f, "  binary_operator: {}", &self.binary_operator).expect("Write failed!");
            write!(f, "  src: {:?}", &self.src).expect("Write failed!");
            write!(f, "  src_2: {:?}", &self.src_2).expect("Write failed!");
            write!(f, "  dst: {:?}", &self.dst).expect("Write failed!");
            write!(f, "  identifier: {}", &self.identifier).expect("Write failed!");
            write!(f, "  comment: {}", &self.comment).expect("Write failed!");
            write!(f, "  data_type: {:?}\n", &self.data_type).expect("Write failed!");
            write!(f, "  assembly_type: {:?}", &self.assembly_type).expect("Write failed!");
            write!(f, "  src_data_type: {:?}", &self.src_data_type).expect("Write failed!");
            write!(f, "  dst_data_type: {:?}", &self.dst_data_type).expect("Write failed!");
            write!(f, "  offset: {:?}", &self.offset).expect("Write failed!");
            write!(f, "}}\n").expect("Write failed!");
        }

        Ok(())
    }
}

#[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
#[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
impl fmt::Display for AsmAstInstruction {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self.instruction_type {

            AsmAstInstructionType::Break => {
                write!(f, "{}", format!("Break id:{}", self.id).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Ret => {
                write!(f, "{}", format!("Ret id:{} {:?}", self.id, self).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Mov => {
                write!(f, "{}", format!("Mov(id:{}, assembly_type:{:?}, src:{:?}, dst:{:?})", self.id, self.assembly_type, self.src, self.dst).as_str()).expect("Write failed!");
            }
            AsmAstInstructionType::ReturnMov => {
                write!(f, "{}", format!("ReturnMov(id:{}, assembly_type:{:?}, src:{:?}, dst:{:?})", self.id, self.assembly_type, self.src, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Movsx => {
                write!(f, "{}", format!("Movsx(id:{}, src:{:?}, dst:{:?})", self.id, self.src, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Unary => {
                write!(f, "{}", format!("Unary(id:{}, unary_operator:{:?}, assembly_type:{:?}, dst:{:?})", self.id, self.unary_operator, self.assembly_type, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Binary => {
                match self.binary_operator {
                    AsmAstBinaryOperator::Add => {
                        write!(f, "{}", format!("Binary(id:{}, ADD, src_2:{:?}, dst:{:?})", self.id, self.src_2, self.dst).as_str()).expect("Write failed!");
                    }
                    AsmAstBinaryOperator::Subtract => {
                        write!(f, "{}", format!("Binary(id:{}, SUB, src_2:{:?}, dst:{:?})", self.id, self.src_2, self.dst).as_str()).expect("Write failed!");
                    }
                    AsmAstBinaryOperator::Multiply => {
                        write!(f, "{}", format!("Binary(id:{}, MUL, src_2:{:?}, dst:{:?})", self.id, self.src_2, self.dst).as_str()).expect("Write failed!");
                    }
                    _ => {
                        todo!();
                    }
                }
            }

            AsmAstInstructionType::Cdq => {
                write!(f, "Cdq id:{}", self.id).expect("Write failed!");
            }

            AsmAstInstructionType::Div => {
                write!(f, "{}", format!("Div(id:{}, dst:{:?})", self.id, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Mod => {
                write!(f, "{}", format!("Mod(id:{}, dst:{:?})", self.id, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Mul => {
                write!(f, "{}", format!("Mul(id:{}, dst:{:?})", self.id, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Cmp => {
                write!(f, "{}", format!("Cmp(id:{}, src:{:?}, src_2:{:?})", self.id, self.src, self.src_2).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Jmp => {
                write!(f, "{}", format!("Jmp(id:{}, src:{:?}, src_2:{:?}, dst:{:?})", self.id, self.src, self.src_2, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::JmpCC => {
                write!(f, "{}", format!("JmpCC(id:{}, src:{:?}, src_2:{:?})", self.id, self.src, self.src_2).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Label => {
                write!(f, "{}", format!("Label(id:{}, src:{:?})", self.id, self.src).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::SetCC => {
                write!(f, "{}", format!("SetCC(id:{}, src:{:?}, dst:{:?})", self.id, self.src, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Lea => {
                write!(f, "{}", format!("Lea(id:{}, src:{:?}, dst:{:?})", self.id, self.src, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::Xor => {
                write!(f, "{}", format!("Xor(id:{}, src:{:?}, dst:{:?})", self.id, self.src, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::FunctionCall => {
                write!(f, "{}", format!("FunctionCall(id:{}, identifier:{:?})", self.id, self.identifier).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::VariableDeclaration => {
                write!(f, "{}", format!("VariableDeclaration(id:{}, identifier:{:?})", self.id, self.identifier).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::AllocateStack => {
                match self.src.operand_type {
                    AsmAstOperandType::Imm(imm_value) => {
                        write!(f, "{}", format!("AllocateStack(id:{}, {:?})", self.id, imm_value).as_str()).expect("Write failed!");
                    }
                    _ => {
                        todo!();
                    }
                }
            }

            AsmAstInstructionType::DeallocateStack => {
                match self.src.operand_type {
                    AsmAstOperandType::Imm(imm_value) => {
                        write!(f, "{}", format!("DeallocateStack(id:{}, {:?})", self.id, imm_value).as_str()).expect("Write failed!");
                    }
                    _ => {
                        todo!();
                    }
                }
            }

            AsmAstInstructionType::Push => {
                write!(f, "{}", format!("Push(id:{}, operand:{:?})", self.id, self.dst).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::ShiftRightArithmetic => {
                write!(f, "{}", format!("ShiftRightArithmetic(id:{}, dst:{:?}, imm:{:?})", self.id, self.dst, self.src).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::GlobalConstantDeclaration => {
                write!(f, "{}", format!("GlobalConstantDeclaration(id:{}, ImmString:{:?})", self.id, self.src).as_str()).expect("Write failed!");
            }

            AsmAstInstructionType::InlineAssembly => {
                todo!();
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsmAstInstructionType {
    Break,
    Ret,
    Mov,
    ReturnMov,
    Movsx,
    Unary,
    Binary,
    Cdq,

    //Idiv,
    Div,
    Mod,

    Mul,
    Cmp,
    Jmp,
    JmpCC,
    SetCC,
    Lea,
    Xor,
    // JumpIfZero,
    // JumpIfNotZero,
    // Copy,
    // Load,
    // Store,
    // GetAddress,
    // AddPtr,
    // CopyToOffset,
    // CopyFromOffset,
    Label,
    FunctionCall,
    AllocateStack,
    DeallocateStack,
    Push,
    // ZeroExtend,
    // SignExtend,
    // Truncate,
    // IntToDouble,
    // DoubleToInt,
    // UIntToDouble,
    // DoubleToUInt,
    VariableDeclaration,
    ShiftRightArithmetic,
    GlobalConstantDeclaration,
    InlineAssembly,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AsmAstOperand {
    pub operand_type: AsmAstOperandType,
}

impl AsmAstOperand {
    pub fn new() -> AsmAstOperand {
        AsmAstOperand {
            operand_type: AsmAstOperandType::Unknown,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsmAstOperandType {

    Imm(i32),
    UnsignedImm(u64),

    ImmString(String),

    FloatImm(f32),
    DoubleImm(f64),

    Reg(AsmAstReg),
    DerefReg(AsmAstReg),

    BaseRegWithOffsetAndSize(AsmAstReg, AsmAstReg, i32),

    Pseudo(String),

    // destination/register name, offset
    // Stack(i32), // implicitly uses the RBP register as a base plus an i32 offset
    PseudoMem(String, i32),

    // on page 375, the Stack Operand is replaced by a more
    // general Memory Operand that uses an explicit register instead of implicit RBP like Stack(i32) did.
    // The format is now BaseRegister (AsmAstReg) + offset (i32)
    Memory(AsmAstReg, i32),

    DirectGetAddress(String),

    // (E)qual, (N)ot (E)qual, (L)essThan, (L)essThan or (E)qual, (G)reaterThan, (G)reaterThan or (E)qual
    ComparisonType(String),

    Label(String),

    Struct(i32),

    Unknown

}

#[derive(Clone, Debug, PartialEq)]
pub enum AsmAstReg {

    AL,
    AH,
    AX,
    EAX,
    RAX,

    BL,
    BH,
    BX, // -> BX
    EBX,
    RBX,

    CL,
    CH,
    CX,
    ECX,
    RCX,

    DX, // -> EDX
    EDX,
    RDX,

    DI,
    EDI,
    RDI,

    SI,
    ESI,
    RSI,

    R8,
    R9,

    R10B,
    R10W,
    R10D,
    R10,

    R11,
    R12,
    R13,
    R14,

    R15B,
    R15W,
    R15D,
    R15,

    RBP, // stack frame base pointer register
    RSP, // stack pointer

    // SSE2 registers for float, double (floating point)
    XMM0,
    XMM1,
    XMM2,
    XMM3,
    XMM4,
    XMM5,
    XMM6,
    XMM7,
    XMM8,
    XMM9,
    XMM10,
    XMM11,
    XMM12,
    XMM13,
    XMM14,
    XMM15
}

pub fn retrieve_base_register(asm_ast_reg: &AsmAstReg) -> AsmAstReg
{
    match asm_ast_reg {

        AsmAstReg::AL | AsmAstReg::AH | AsmAstReg::AX | AsmAstReg::EAX | AsmAstReg::RAX => {
            AsmAstReg::RAX
        }

        AsmAstReg::BL | AsmAstReg::BH | AsmAstReg::BX | AsmAstReg::EBX | AsmAstReg::RBX => {
            AsmAstReg::RBX
        }

        AsmAstReg::R10B | AsmAstReg::R10W | AsmAstReg::R10D | AsmAstReg::R10 => {
            AsmAstReg::R10
        }

        AsmAstReg::R15B | AsmAstReg::R15W | AsmAstReg::R15D | AsmAstReg::R15 => {
            AsmAstReg::R15
        }

        _ => {
            panic!();
        }
    }
}

impl From<&str> for AsmAstReg {
    fn from(string_val: &str) -> Self {
        match string_val.to_lowercase().as_str() {
            "ax" => {
                return AsmAstReg::AX;
            }
            _ => {
                todo!();
            }
        }
    }
}

impl From<&String> for AsmAstReg {
    fn from(string_val: &String) -> Self {
        // DEBUG
        // println!("val '{}'", string_val);
        match string_val.to_lowercase().as_str() {
            "ax" => {
                return AsmAstReg::AX;
            }
            "eax" => {
                return AsmAstReg::EAX;
            }
            "rax" => {
                return AsmAstReg::RAX;
            }
            _ => {
                todo!();
            }
        }
    }
}

impl AsmAstReg {

    pub fn is_sse2(&self) -> bool {
        match self {
            AsmAstReg::XMM0 |
            AsmAstReg::XMM1 |
            AsmAstReg::XMM2 |
            AsmAstReg::XMM3 |
            AsmAstReg::XMM4 |
            AsmAstReg::XMM5 |
            AsmAstReg::XMM6 |
            AsmAstReg::XMM7 |
            AsmAstReg::XMM8 |
            AsmAstReg::XMM9 |
            AsmAstReg::XMM10 |
            AsmAstReg::XMM11 |
            AsmAstReg::XMM12 |
            AsmAstReg::XMM13 |
            AsmAstReg::XMM14 |
            AsmAstReg::XMM15 => {
                return true;
            }
            _ => {
                return false;
            }
        }
    }

    pub(crate) fn output_register_matching_datatype(&self,
        data_type: &AsmAstAssemblyType) -> String
    {
        let mut string_buffer = String::from("");

        match self {
            AsmAstReg::AL => {
                string_buffer.push_str("al");
            }
            AsmAstReg::AH => {
                string_buffer.push_str("ah");
            }
            AsmAstReg::AX | AsmAstReg::EAX | AsmAstReg::RAX => {
                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("al");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                        string_buffer.push_str("ax");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("eax");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("rax");
                    }
                    AsmAstAssemblyType::Struct(struct_decl) => {
                        // an entire struct has been packed into the RAX register
                        // if the Windows ABI detects a struct which is at most 8 byte
                        // in size and fits into RAX
                        string_buffer.push_str("rax");
                    }
                    _ => {
                        panic!("Unhandled data_type: {:?} for register: {:?}", data_type, self);
                    }
                }
            }

            AsmAstReg::BX => {
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("bl");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("ebx");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword=> {
                        string_buffer.push_str("rbx");
                    }
                    _ => {
                        panic!("Unhandled datatype: '{:?}'", data_type);
                    }
                }
            }
            AsmAstReg::EBX => {
                string_buffer.push_str("ebx");
            }
            AsmAstReg::RBX => {
                string_buffer.push_str("rbx");
            }

            AsmAstReg::CH | AsmAstReg::CL | AsmAstReg::CX | AsmAstReg::ECX | AsmAstReg::RCX => {
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("cl");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                        string_buffer.push_str("cx");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("ecx");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("rcx");
                    }
                    //AsmAstAssemblyType::Float => {
                    //    string_buffer.push_str("ecx");
                    //}
                    //AsmAstAssemblyType::Double => {
                    //    string_buffer.push_str("ecx");
                    //}
                    _ => {
                        panic!("Unhandled: {:?}", data_type);
                    }
                }
            }

            AsmAstReg::DX | AsmAstReg::EDX | AsmAstReg::RDX => {
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("dl");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                        string_buffer.push_str("dx");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("edx");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("rdx");
                    }
                    _ => {
                        panic!("");
                    }
                }
            }

            AsmAstReg::DI => {
                // string_buffer.push_str("di");
                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("dil");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                        string_buffer.push_str("di");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("edi");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("rdi");
                    }
                    _ => {
                        panic!("Unhandled DataType: {:?}", data_type);
                    }
                }
            }

            AsmAstReg::SI => {
                // string_buffer.push_str("rsi");
                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("si");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                        string_buffer.push_str("si");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("esi");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("rsi");
                    }
                    _ => {
                        panic!("");
                    }
                }
            }

            AsmAstReg::RBP => {
                string_buffer.push_str("rbp");
            }
            AsmAstReg::RSP => {
                string_buffer.push_str("rsp");
            }

            AsmAstReg::R8 => {
                string_buffer.push_str("r8");

                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::UnsignedDoubleword | AsmAstAssemblyType::Doubleword => {
                        string_buffer.push_str("d");
                    }
                    AsmAstAssemblyType::UnsignedQuadword | AsmAstAssemblyType::Quadword => {
                        string_buffer.push_str("");
                    }
                    AsmAstAssemblyType::Unknown => {
                        panic!("Has no type! Found: {:?}", data_type);
                    }
                    _ => {
                        panic!("Unknown Type: {:?}", data_type);
                    }
                }
            }

            AsmAstReg::R9 => {
                string_buffer.push_str("r9");

                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                        string_buffer.push_str("d");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("");
                    }
                    AsmAstAssemblyType::Unknown => {
                        panic!("Has no type! Found: {:?}", data_type);
                    }
                    _ => {
                        panic!("Unknown Type: {:?}", data_type);
                    }
                }
            }

            AsmAstReg::R10B | AsmAstReg::R10W | AsmAstReg::R10D | AsmAstReg::R10 => {
                string_buffer.push_str("r10");

                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                        string_buffer.push_str("b");
                    }
                    AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord=> {
                        string_buffer.push_str("w");
                    }
                    AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword=> {
                        string_buffer.push_str("d");
                    }
                    AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                        string_buffer.push_str("");
                    }

                    AsmAstAssemblyType::Float | AsmAstAssemblyType::Double => {
                        panic!("Cannot combine r10 with Float or Double types! Found: {:?}", data_type);
                    }

                    AsmAstAssemblyType::Struct(struc_decl_name) => {
                        string_buffer.push_str(format!("struc_decl_name: '{:?}'", struc_decl_name).as_str());
                    }

                    AsmAstAssemblyType::Unknown => {
                        panic!("Has no type! Found: {:?}", data_type);
                    }
                }
            }
            AsmAstReg::R15 => {
                string_buffer.push_str("r15");

                // append suffix for data type
                match data_type {
                    AsmAstAssemblyType::Byte => {
                        string_buffer.push_str("b");
                    }
                    AsmAstAssemblyType::Doubleword => {
                        string_buffer.push_str("d");
                    }
                    AsmAstAssemblyType::Quadword => {
                        string_buffer.push_str("");
                    }
                    AsmAstAssemblyType::Unknown => {
                        panic!("Has no type! Found: {:?}", data_type);
                    }
                    _ => {
                        panic!("Unknown Type: {:?}", data_type);
                    }
                }
            }

            AsmAstReg::XMM0 => { string_buffer.push_str("xmm0"); }
            AsmAstReg::XMM1 => { string_buffer.push_str("xmm1"); }
            AsmAstReg::XMM2 => { string_buffer.push_str("xmm2"); }
            AsmAstReg::XMM3 => { string_buffer.push_str("xmm3"); }
            AsmAstReg::XMM4 => { string_buffer.push_str("xmm4"); }
            AsmAstReg::XMM5 => { string_buffer.push_str("xmm5"); }
            AsmAstReg::XMM6 => { string_buffer.push_str("xmm6"); }
            AsmAstReg::XMM7 => { string_buffer.push_str("xmm7"); }
            AsmAstReg::XMM8 => { string_buffer.push_str("xmm8"); }
            AsmAstReg::XMM9 => { string_buffer.push_str("xmm9"); }
            AsmAstReg::XMM10 => { string_buffer.push_str("xmm10"); }
            AsmAstReg::XMM11 => { string_buffer.push_str("xmm11"); }
            AsmAstReg::XMM12 => { string_buffer.push_str("xmm12"); }
            AsmAstReg::XMM13 => { string_buffer.push_str("xmm13"); }
            AsmAstReg::XMM14 => { string_buffer.push_str("xmm14"); }
            AsmAstReg::XMM15 => { string_buffer.push_str("xmm15"); }

            _ => {
                panic!("Unhandled: {}", self);
            }
        }

        string_buffer
    }
}

impl fmt::Display for AsmAstReg {

    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            // AsmAstReg::AX => write!(f, "eax"),
            // AsmAstReg::BX => write!(f, "ebx"),
            // AsmAstReg::DX => write!(f, "edx"),
            // AsmAstReg::CX => write!(f, "ecx"),
            // AsmAstReg::DI => write!(f, "edi"),
            // AsmAstReg::SI => write!(f, "esi"),

            AsmAstReg::AL => write!(f, "al"),
            AsmAstReg::AH => write!(f, "ah"),
            AsmAstReg::AX => write!(f, "ax"),
            AsmAstReg::EAX => write!(f, "eax"),
            AsmAstReg::RAX => write!(f, "rax"),

            AsmAstReg::BL => write!(f, "Bl"),
            AsmAstReg::BH => write!(f, "bh"),
            AsmAstReg::BX => write!(f, "bx"),
            AsmAstReg::EBX => write!(f, "ebx"),
            AsmAstReg::RBX => write!(f, "rbx"),

            AsmAstReg::CL => write!(f, "cl"),
            AsmAstReg::CH => write!(f, "ch"),
            AsmAstReg::CX => write!(f, "cx"),
            AsmAstReg::ECX => write!(f, "ecx"),
            AsmAstReg::RCX => write!(f, "rcx"),

            AsmAstReg::DX => write!(f, "dx"),
            AsmAstReg::EDX => write!(f, "edx"),
            AsmAstReg::RDX => write!(f, "rdx"),

            AsmAstReg::DI => write!(f, "di"),
            AsmAstReg::EDI => write!(f, "edi"),
            AsmAstReg::RDI => write!(f, "rdi"),

            AsmAstReg::SI => write!(f, "si"),
            AsmAstReg::ESI => write!(f, "esi"),
            AsmAstReg::RSI => write!(f, "rsi"),

            AsmAstReg::R8 => write!(f, "r8"),
            // AsmAstReg::R8 => write!(f, "r8d"),

            AsmAstReg::R9 => write!(f, "r9"),
            // AsmAstReg::R9 => write!(f, "r9d"),

            AsmAstReg::R10B=> write!(f, "r10b"),
            AsmAstReg::R10W=> write!(f, "r10w"),
            AsmAstReg::R10D => write!(f, "r10d"),
            AsmAstReg::R10 => write!(f, "r10"),
            AsmAstReg::R11 => write!(f, "r11"),
            AsmAstReg::R12 => write!(f, "r12"),
            AsmAstReg::R13 => write!(f, "r13"),
            AsmAstReg::R14 => write!(f, "r14"),

            AsmAstReg::R15B => write!(f, "r15B"),
            AsmAstReg::R15W => write!(f, "r15W"),
            AsmAstReg::R15D => write!(f, "r15D"),
            AsmAstReg::R15 => write!(f, "r15"),

            AsmAstReg::RBP => write!(f, "rbp"),
            AsmAstReg::RSP => write!(f, "rsp"),

            AsmAstReg::XMM0 => write!(f, "xmm0"),
            AsmAstReg::XMM1 => write!(f, "xmm1"),
            AsmAstReg::XMM2 => write!(f, "xmm2"),
            AsmAstReg::XMM3 => write!(f, "xmm3"),
            AsmAstReg::XMM4 => write!(f, "xmm4"),
            AsmAstReg::XMM5 => write!(f, "xmm5"),
            AsmAstReg::XMM6 => write!(f, "xmm6"),
            AsmAstReg::XMM7 => write!(f, "xmm7"),
            AsmAstReg::XMM8 => write!(f, "xmm8"),
            AsmAstReg::XMM9 => write!(f, "xmm9"),
            AsmAstReg::XMM10 => write!(f, "xmm10"),
            AsmAstReg::XMM11 => write!(f, "xmm11"),
            AsmAstReg::XMM12 => write!(f, "xmm12"),
            AsmAstReg::XMM13 => write!(f, "xmm13"),
            AsmAstReg::XMM14 => write!(f, "xmm14"),
            AsmAstReg::XMM15 => write!(f, "xmm15")
        }
    }
}

#[derive(Clone, Debug)]
pub enum AsmAstUnaryOperator {
    Neg,
    Not,
    Increment,
    Decrement,
    AddAssignment,
    SubAssignment,
    MulAssignment,
}

#[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
#[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
impl fmt::Display for AsmAstUnaryOperator {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self {
            AsmAstUnaryOperator::Neg => {
                write!(f, "neg").expect("Write failed!");
            }
            AsmAstUnaryOperator::Not => {
                write!(f, "not").expect("Write failed!");
            }
            AsmAstUnaryOperator::Increment => {
                write!(f, "increment").expect("Write failed!");
            }
            AsmAstUnaryOperator::Decrement => {
                write!(f, "decrement").expect("Write failed!");
            }
            AsmAstUnaryOperator::AddAssignment => {
                write!(f, "add_assignment").expect("Write failed!");
            }
            AsmAstUnaryOperator::SubAssignment => {
                write!(f, "sub_assignment").expect("Write failed!");
            }
            AsmAstUnaryOperator::MulAssignment => {
                write!(f, "mul_assignment").expect("Write failed!");
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum AsmAstBinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,

    And, // binary AND '&'
    Or, // binary OR '|'
    Xor,
    LeftShift,
    RightShift,

    LogicalAnd, // logical AND '&&'
    LogicalOr, // logical OR '||'

    AddAssignment,
    SubAssignment,
}

#[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
#[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
impl fmt::Display for AsmAstBinaryOperator {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self {

            AsmAstBinaryOperator::Add => {
                write!(f, "add").expect("Write failed!");
            }

            AsmAstBinaryOperator::Subtract => {
                write!(f, "sub").expect("Write failed!");
            }

            AsmAstBinaryOperator::Multiply => {
                write!(f, "mul").expect("Write failed!");
            }

            AsmAstBinaryOperator::Divide => {
                write!(f, "div").expect("Write failed!");
            }

            AsmAstBinaryOperator::Remainder => {
                write!(f, "mod").expect("Write failed!");
            }

            AsmAstBinaryOperator::Equal => {
                write!(f, "Equal").expect("Write failed!");
            }

            AsmAstBinaryOperator::NotEqual => {
                write!(f, "NotEqual").expect("Write failed!");
            }

            AsmAstBinaryOperator::LessThan => {
                write!(f, "LessThan").expect("Write failed!");
            }

            AsmAstBinaryOperator::LessThanOrEqual => {
                write!(f, "LessThanOrEqual").expect("Write failed!");
            }

            AsmAstBinaryOperator::GreaterThan => {
                write!(f, "GreaterThan").expect("Write failed!");
            }

            AsmAstBinaryOperator::GreaterThanOrEqual => {
                write!(f, "GreaterThanOrEqual").expect("Write failed!");
            }

            AsmAstBinaryOperator::And => {
                write!(f, "And").expect("Write failed!");
            }

            AsmAstBinaryOperator::Or => {
                write!(f, "Or").expect("Write failed!");
            }

            AsmAstBinaryOperator::Xor => {
                write!(f, "Xor").expect("Write failed!");
            }

            AsmAstBinaryOperator::LeftShift => {
                write!(f, "LeftShift").expect("Write failed!");
            }

            AsmAstBinaryOperator::RightShift => {
                write!(f, "RightShift").expect("Write failed!");
            }

            AsmAstBinaryOperator::LogicalAnd => {
                write!(f, "LogicalAnd").expect("Write failed!");
            }

            AsmAstBinaryOperator::LogicalOr => {
                write!(f, "LogicalOr").expect("Write failed!");
            }

            AsmAstBinaryOperator::AddAssignment => {
                write!(f, "AddAssignment").expect("Write failed!");
            }

            AsmAstBinaryOperator::SubAssignment => {
                write!(f, "SubAssignment").expect("Write failed!");
            }
        }

        Ok(())
    }
}

// This function is called to print the intermediate ASM to a file!
// This is debug functionality to debug the intermediate AST generation!
pub fn print_intermediate_asm_ast_program(program: &AsmAstProgram, string_buffer: &mut String, indent: usize) {

    // indent
    let indent_string = std::iter::repeat(" ").take(indent * 2).collect::<String>();
    string_buffer.push_str(&indent_string);

    // add program
    string_buffer.push_str(format!("Program(\"{}\")\n", program.name).as_str());

    // print functions in program
    for i in 0..program.functions.len() {
        //print_asm_ast_function(&program.functions[i], string_buffer, indent + 1);
        let instr = &program.functions[i];
        match instr {
            AsmAstFunctionElement(function) => {
                print_asm_ast_function(function, string_buffer, indent + 1);
            }
            InlineAssemblyElement(inline_assembly) => {
                print_asm_ast_inline_assembly(inline_assembly, string_buffer, indent + 1);
            }
        }
    }
}

pub fn print_asm_ast_function(function: &AsmAstFunction, string_buffer: &mut String, indent: usize) {

    // indent
    let indent_string = std::iter::repeat(" ").take(indent * 2).collect::<String>();
    string_buffer.push_str(&indent_string);

    // add function
    string_buffer.push_str("\n\n\n\n");
    string_buffer.push_str(format!("Function(\"{}\")", function.name).as_str());

    // print instructions in function
    for i in 0..function.body.len() {
        print_asm_ast_instruction(&function.body[i], string_buffer, indent + 1);
    }
}

pub fn print_asm_ast_inline_assembly(inline_assembly: &InlineAssembly, string_buffer: &mut String, indent: usize) {

    // indent
    let indent_string = std::iter::repeat(" ").take(indent * 2).collect::<String>();
    string_buffer.push_str(&indent_string);

    // add inline assembly code
    string_buffer.push_str("\n\n\n\n");
    string_buffer.push_str(format!("Inline_Assembly(\"{}\")", inline_assembly.code).as_str());
}

/// The purpose of print_asm_ast_instruction() is it to print intermediate
/// assembly into a string buffer so that string buffer can be written
/// into a file on disk for debugging
pub fn print_asm_ast_instruction(asm_ast_instruction: &AsmAstInstruction,
    string_buffer: &mut String, indent: usize)
{
    let double_indent_string = std::iter::repeat(" ").take(indent * 4).collect::<String>();
    let tripple_indent_string = std::iter::repeat(" ").take(indent * 6).collect::<String>();

    if asm_ast_instruction.comment.len() > 0usize {
        string_buffer.push_str(format!("\n{}\n", &asm_ast_instruction.comment.clone()).as_str());
    }

    // indent
    let indent_string = std::iter::repeat(" ").take(indent * 2).collect::<String>();
    string_buffer.push_str(&indent_string);

    match &asm_ast_instruction.instruction_type {

        AsmAstInstructionType::Cdq => {
            string_buffer.push_str(format!("Cdq id:{}\n", asm_ast_instruction.id).as_str());
        }

        AsmAstInstructionType::Div => {
            string_buffer.push_str(format!("Div id:{}\n",asm_ast_instruction.id).as_str());
        }

        AsmAstInstructionType::Break => {
            string_buffer.push_str(format!("Break id:{}\n",asm_ast_instruction.id).as_str());
        }

        AsmAstInstructionType::Ret => {
            string_buffer.push_str(format!("Ret id:{}\n",asm_ast_instruction.id).as_str());
        }

        AsmAstInstructionType::Mov => {
            string_buffer.push_str(format!("Mov(id:{},\n\t\tassembly_type:{:?},\n\t\tsrc:{:?},\n\t\tdst:{:?},\n\t\toffset:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.assembly_type,
                asm_ast_instruction.src,
                asm_ast_instruction.dst,
                asm_ast_instruction.offset).as_str());
        }
        AsmAstInstructionType::ReturnMov => {
            string_buffer.push_str(format!("ReturnMov(id:{},\n\t\tassembly_type:{:?},\n\t\tsrc:{:?},\n\t\tdst:{:?},\n\t\toffset:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.assembly_type,
                asm_ast_instruction.src,
                asm_ast_instruction.dst,
                asm_ast_instruction.offset).as_str());
        }

        AsmAstInstructionType::Movsx => {
            string_buffer.push_str(format!("Movsx(id:{}, src:{:?}, dst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::Unary => {
            match asm_ast_instruction.src.operand_type {
                AsmAstOperandType::Unknown => {
                    string_buffer.push_str(format!("Unary(id:{}, unary_operator:{:?}, assembly_type:{:?}, dst:{:?})\n",
                        asm_ast_instruction.id,
                        asm_ast_instruction.unary_operator,
                        asm_ast_instruction.assembly_type,
                        asm_ast_instruction.dst
                    ).as_str());
                }
                _ => {
                    string_buffer.push_str(format!("Unary(id:{}, unary_operator:{:?}, assembly_type:{:?}, dst:{:?}, src:{:?})\n",
                        asm_ast_instruction.id,
                        asm_ast_instruction.unary_operator,
                        asm_ast_instruction.assembly_type,
                        asm_ast_instruction.dst,
                        asm_ast_instruction.src
                    ).as_str());
                }
            }
        }

        AsmAstInstructionType::Binary => {
            string_buffer.push_str(format!("Binary(id:{}, \nbinary_operator:{:?}, \nassembly_type:{:?}, \nsrc_2:{:?}, \ndst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.binary_operator,
                asm_ast_instruction.assembly_type,
                asm_ast_instruction.src_2,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::Mul => {
            string_buffer.push_str(format!("Mul(id:{}, assembly_type:{:?}, src_2:{:?}, dst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.assembly_type,
                asm_ast_instruction.src_2,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::Mod => {
            string_buffer.push_str(format!("Mod(id:{}, assembly_type:{:?}, src_2:{:?}, dst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.assembly_type,
                asm_ast_instruction.src_2,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::Lea => {
            string_buffer.push_str(format!("Lea(id:{}, src:{:?}, dst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::Xor => {
            string_buffer.push_str(format!("Xor(id:{}, src:{:?}, dst:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src,
                asm_ast_instruction.dst).as_str());
        }

        AsmAstInstructionType::AllocateStack => {
            match asm_ast_instruction.src.operand_type {
                AsmAstOperandType::Imm(imm_value) => {
                    string_buffer.push_str(format!("AllocateStack(id:{}, {:?})\n",
                        asm_ast_instruction.id,
                        imm_value).as_str());
                }
                _ => {
                    panic!("{}", format!("Unhandled ASM AST operand_type: '{:?}'!\n", asm_ast_instruction.src.operand_type).as_str());
                }
            }
        }

        AsmAstInstructionType::DeallocateStack => {
            match asm_ast_instruction.src.operand_type {
                AsmAstOperandType::Imm(imm_value) => {
                    string_buffer.push_str(format!("DeallocateStack(id:{}, {:?})\n",
                    asm_ast_instruction.id,
                    imm_value).as_str());
                }
                _ => {
                    panic!("{}", format!("Unhandled ASM AST operand_type: '{:?}'!\n", asm_ast_instruction.src.operand_type).as_str());
                }
            }
        }

        AsmAstInstructionType::Label => {
            string_buffer.push_str(format!("Label(id:{}, value:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src).as_str());
        }

        AsmAstInstructionType::Cmp => {
            string_buffer.push_str(format!("Cmp(id:{}, unary_operator:{:?},\n{}assembly_type:{:?},\n{}dst:{:?},\n{}src_2:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.unary_operator,
                tripple_indent_string,
                asm_ast_instruction.assembly_type,
                tripple_indent_string,
                asm_ast_instruction.dst,
                tripple_indent_string,
                asm_ast_instruction.src_2
            ).as_str());
        }

        AsmAstInstructionType::SetCC => {
            string_buffer.push_str(format!("SetCC(id:{}, dst:{:?}, src:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.dst,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::JmpCC => {
            string_buffer.push_str(format!("JmpCC(id:{}, dst:{:?}, src:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.dst,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::Jmp => {
            string_buffer.push_str(format!("Jmp(id:{}, dst:{:?}, src:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.dst,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::FunctionCall => {
            string_buffer.push_str(format!("FunctionCall(id:{}, function_identifier:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.identifier
            ).as_str());
        }

        AsmAstInstructionType::ShiftRightArithmetic => {
            string_buffer.push_str(format!("ShiftRightArithmetic(id:{}, reg:{:?}, imm:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.dst,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::GlobalConstantDeclaration => {
            string_buffer.push_str(format!("GlobalConstantDeclaration(id:{}, immString:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::InlineAssembly => {
            // println!("[asm_ast.rs::print_asm_ast_instruction()] AsmAstInstructionType::InlineAssembly");
            string_buffer.push_str(format!("InlineAssembly(id:{}, immString:{:?})\n",
                asm_ast_instruction.id,
                asm_ast_instruction.src
            ).as_str());
        }

        AsmAstInstructionType::Push => {
            todo!("");
        }

        _ => {
            panic!("{}", format!("Unhandled AsmAstInstructionType: '{:?}'!\n", asm_ast_instruction.instruction_type).as_str());
        }
    }
}

// AsmAstReg::CX | AsmAstReg::ECX | AsmAstReg::RCX => {
            //     match data_type {
            //         AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
            //             string_buffer.push_str("cl");
            //         }
            //         AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
            //             string_buffer.push_str("ecx");
            //         }
            //         AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
            //             string_buffer.push_str("rcx");
            //         }
            //         _ => {
            //             panic!("");
            //         }
            //     }
            // }
            // AsmAstReg::RCX => {
            //     string_buffer.push_str("rcx");
            // }

            // AsmAstReg::EAX => {
            //     // panic!("Unhandled: {}", self);
            //     // append suffix for data type
            //     match data_type {
            //         AsmAstAssemblyType::Doubleword => {
            //             string_buffer.push_str("eax");
            //         }
            //         _ => {
            //             panic!("");
            //         }
            //     }
            // }
            // AsmAstReg::RAX => {
            //     // // panic!("Unhandled: {}", self);
            //     // // append suffix for data type
            //     // match data_type_size {
            //     //     AsmAstAssemblyType::Doubleword => {
            //     //         string_buffer.push_str("rax");
            //     //     }
            //     //     _ => {
            //     //         panic!("");
            //     //     }
            //     // }
            //     string_buffer.push_str("rax");
            // }
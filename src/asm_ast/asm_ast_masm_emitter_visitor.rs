use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::asm_ast::asm_ast::AsmAstReg::EAX;
use crate::asm_ast::asm_ast::AsmAstAssemblyType;
use crate::asm_ast::asm_ast::ProgramElement::AsmAstFunctionElement;
use crate::asm_ast::asm_ast::ProgramElement::InlineAssemblyElement;
use crate::common::data_type::DataType;
use crate::common::data_type::DataType::DataTypeInt;
use crate::common::string_handling::rem_first_and_last;
use crate::common::string_handling::rem_first_and_last_matches;
use crate::tacky::tacky::Program;
use crate::tacky::tacky::TopLevel;
use crate::tacky::tacky::TopLevelType;
use crate::tacky::tacky::ValueElement;
use crate::tacky::tacky::Instruction;
use crate::tacky::tacky::InstructionType;
use crate::tacky::tacky::UnaryOperator;
use crate::tacky::tacky::BinaryOperator;

use crate::AsmAstProgram;
use crate::asm_ast::asm_ast::AsmAstFunction;
use crate::asm_ast::asm_ast::AsmAstInstruction;
use crate::asm_ast::asm_ast::AsmAstInstructionType;
use crate::asm_ast::asm_ast::AsmAstReg;
use crate::asm_ast::asm_ast::AsmAstOperand;
use crate::asm_ast::asm_ast::AsmAstOperandType;
use crate::asm_ast::asm_ast::AsmAstUnaryOperator;
use crate::asm_ast::asm_ast::AsmAstBinaryOperator;
use crate::asm_ast::asm_ast_masm_emitter_visitor::AsmAstOperandType::ComparisonType;

//
// Output MASM assembly
//
// 1. src\c_ast\IdentifierResolutionVisitor - checks for duplicate or undeclared variable names
// 2. src\c_ast\type_checking_visitor.rs - performs type checking. The rules that are checked are documented in the file itself
// 3. src\tacky\tacky_visitor.rs - Generate TACKY (from AST)
// 4. src\asm_ast\tacky_to_intermediate_asm_conversion_visitor.rs - Converts the AST into a ASM AST for assembly with a precursory form of mnenomics
// 5. src\asm_ast\asm_ast_fixup_visitor.rs - replacing pseudo operands/variables with stack addresses
// 6. asm_ast/AsmAstMasmEmitterVisitor / asm_ast/AsmAstASEmitterVisitor / ...
//
// Irvine page 70 registers
//

pub enum DataTypeSize {
    Byte, // 1 Byte
    Word, // 2 Byte
    DWord, // 4 Byte
    QWord, // 8 Byte
}

pub struct AsmAstMasmEmitterVisitor {
    pub stack_size: usize,
    pub string_buffer: String,
    pub stack_offset_map: HashMap::<String, i32>,
    pub print_to_console: bool,
    type_system: Rc<RefCell<HashMap::<String, DataType>>>,

    debug: bool,
}

impl AsmAstMasmEmitterVisitor {

    pub fn new(type_system_param: Rc<RefCell<HashMap::<String, DataType>>>) -> AsmAstMasmEmitterVisitor {
        AsmAstMasmEmitterVisitor {
            stack_size: 0,
            string_buffer: String::from(""),
            stack_offset_map: HashMap::<String, i32>::new(),
            print_to_console: false,
            type_system: type_system_param,

            debug: false,
        }
    }

    // util
    //
    //

    pub fn add_stack_variable(&self,
        assembly_type: &AsmAstAssemblyType,
        stack_offset: &i32,
        register: &AsmAstReg) -> String
    {
        match assembly_type {

            AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp+{}]", stack_offset);
                    }
                    format!("byte ptr [{}]", register.output_register_matching_datatype(&assembly_type))
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp{}]", stack_offset);
                    }
                    if *stack_offset < 0 {
                        format!("byte ptr [{}{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    } else {
                        format!("byte ptr [{}+{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    }
                }
            }

            AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp+{}]", stack_offset);
                    }
                    format!("word ptr [{}+{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp{}]", stack_offset);
                    }
                    format!("word ptr [{}{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                }
            }

            AsmAstAssemblyType::Float | AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [rbp+{}]", stack_offset);
                    }
                    format!("dword ptr [{}]", register.output_register_matching_datatype(&assembly_type))
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [rbp{}]", stack_offset);
                    }
                    if *stack_offset < 0 {
                        format!("dword ptr [{}{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    } else {
                        format!("dword ptr [{}+{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    }
                }
            }

            AsmAstAssemblyType::Double | AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp+{}]", stack_offset);
                    }
                    format!("qword ptr [{}]", register.output_register_matching_datatype(&assembly_type))
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp{}]", stack_offset);
                    }
                    if *stack_offset < 0 {
                        format!("qword ptr [{}{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    } else {
                        format!("qword ptr [{}+{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
                    }
                }
            }

            AsmAstAssemblyType::Struct(struct_decl) => {
                // for res\C\samples\c_samples\struct_return_0.c
                format!("QWORD PTR [{}+{}]", register.output_register_matching_datatype(&assembly_type), stack_offset)
            }

            _ => {
                unimplemented!("Unimplemented type: {:?}", &assembly_type);
            }
        }
    }

    pub fn add_stack_variable_with_register_offset(&self,
        data_type_size: &AsmAstAssemblyType,
        offset_register: &AsmAstReg,
        stack_offset: &i32,
        register: &AsmAstReg) -> String
    {
        match data_type_size {

            AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [{}+{}]", register.to_string(), stack_offset);
                    }
                    format!("byte ptr [{}+{}]", register.to_string(), stack_offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp{}]", stack_offset);
                    }
                    //format!("byte ptr [{}{}]", register.to_string(), stack_offset)
                    //format!("byte ptr [{}-{}+{}*4]", register.to_string(), stack_offset, offset_register)

                    // stack_offset might be a negative value because the stack grows towards zero and
                    // a new stack element is added by subtracting from the stack base pointer.
                    // If the value is negative, do not insert another minus operator!
                    if *stack_offset < 0i32 {
                        format!("byte ptr [{}{}+{}*1]", register.to_string(), stack_offset, offset_register)
                    } else {
                        format!("byte ptr [{}-{}+{}*1]", register.to_string(), stack_offset, offset_register)
                    }
                }
            }

            AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp+{}]", stack_offset);
                    }
                    format!("word ptr [{}+{}]", register.to_string(), stack_offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp{}]", stack_offset);
                    }
                    format!("word ptr [{}{}]", register.to_string(), stack_offset)
                }
            }

            AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                // if *stack_offset == 0 {
                //     // DEBUG
                //     if self.print_to_console {
                //         print!("dword ptr [{}+{}]", register.to_string(), stack_val);
                //     }
                //     format!("dword ptr [{}+{}]", register.to_string(), stack_val)
                // } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [{}-{}+{}*4]", register.to_string(), stack_offset, offset_register);
                    }
                    if *stack_offset < 0i32 {
                        format!("dword ptr [{}{}+{}*4]", register.to_string(), stack_offset, offset_register)
                    } else {
                        format!("dword ptr [{}{}+{}*4]", register.to_string(), stack_offset, offset_register)
                    }
                // }
            }

            AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                if *stack_offset == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp+{}]", stack_offset);
                    }
                    format!("qword ptr [{}+{}]", register.to_string(), stack_offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [{}-{}+{}*8]", register.to_string(), stack_offset, offset_register);
                    }
                    format!("   qword ptr [{}-{}+{}*8]", register.to_string(), stack_offset, offset_register)
                }
            }

            _ => {
                unimplemented!("Unimplemented type: {:?}", &data_type_size);
            }
        }
    }

    pub fn add_stack_variable_with_immediate_offset_float(&self,
        data_type_size: &AsmAstAssemblyType,
        offset_imm: &f32,
        stack_val: &i32,
        register: &AsmAstReg) -> String
    {
        if *stack_val == 0 {
            // DEBUG
            if self.print_to_console {
                print!("dword ptr [{}+{}-{}*4]", register.to_string(), stack_val, offset_imm);
            }
            format!("dword ptr [{}+{}-{}*4]", register.to_string(), stack_val, offset_imm)
        } else {
            // DEBUG
            if self.print_to_console {
                print!("dword ptr [{}{}-{}*4]", register.to_string(), stack_val, offset_imm);
            }
            format!("dword ptr [{}{}-{}*4]", register.to_string(), stack_val, offset_imm)
        }
    }

    pub fn add_stack_variable_with_immediate_offset(&self,
        data_type_size: &AsmAstAssemblyType,
        offset_imm: &i32,
        stack_val: &i32,
        register: &AsmAstReg) -> String
    {
        match data_type_size {

            AsmAstAssemblyType::Byte => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp+{}]", stack_val);
                    }
                    format!("byte ptr [{}+{}]", register.to_string(), stack_val)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp{}]", stack_val);
                    }
                    format!("byte ptr [{}{}]", register.to_string(), stack_val)
                }
            }

            AsmAstAssemblyType::Word => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp+{}]", stack_val);
                    }
                    format!("word ptr [{}+{}]", register.to_string(), stack_val)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp{}]", stack_val);
                    }
                    format!("word ptr [{}{}]", register.to_string(), stack_val)
                }
            }

            AsmAstAssemblyType::Doubleword => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [{}+{}-{}*4]", register.to_string(), stack_val, offset_imm);
                    }
                    format!("dword ptr [{}+{}-{}*4]", register.to_string(), stack_val, offset_imm)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [{}{}-{}*4]", register.to_string(), stack_val, offset_imm);
                    }
                    format!("dword ptr [{}{}-{}*4]", register.to_string(), stack_val, offset_imm)
                }
            }

            AsmAstAssemblyType::Quadword => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp+{}]", stack_val);
                    }
                    format!("qword ptr [{}+{}]", register.to_string(), stack_val)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp{}]", stack_val);
                    }
                    format!("qword ptr [{}{}]", register.to_string(), stack_val)
                }
            }

            _ => {
                unimplemented!("Unimplemented type: {:?}", &data_type_size);
            }
        }
    }

    pub fn add_stack_variable_with_offset(&self,
        data_type_size: &AsmAstAssemblyType,
        stack_val: &i32,
        offset: &i32,
        register: &AsmAstReg) -> String
    {
        match data_type_size {
            AsmAstAssemblyType::Byte | AsmAstAssemblyType::UnsignedByte => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        // print!("byte ptr [rbp+{}+{}]", stack_val, offset);
                        print!("byte ptr [rbp+{}-{}]", stack_val, offset);
                    }
                    // format!("byte ptr [{}+{}+{}]", register.to_string(), stack_val, offset)
                    format!("byte ptr [{}+{}-{}]", register.to_string(), stack_val, offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("byte ptr [rbp{}+{}]", stack_val, offset);
                    }
                    format!("byte ptr [{}{}+{}]", register.to_string(), stack_val, offset)
                }
            }
            AsmAstAssemblyType::Word | AsmAstAssemblyType::UnsignedWord => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        // print!("word ptr [rbp+{}+{}]", stack_val, offset);
                        print!("word ptr [rbp+{}-{}]", stack_val, offset);
                    }
                    // format!("word ptr [{}+{}+{}]", register.to_string(), stack_val, offset)
                    format!("word ptr [{}+{}-{}]", register.to_string(), stack_val, offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("word ptr [rbp{}+{}]", stack_val, offset);
                    }
                    format!("word ptr [{}{}+{}]", register.to_string(), stack_val, offset)
                }
            }
            AsmAstAssemblyType::Doubleword | AsmAstAssemblyType::UnsignedDoubleword => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        // print!("dword ptr [rbp+{}+{}]", stack_val, offset);
                        print!("dword ptr [rbp+{}-{}]", stack_val, offset);
                    }
                    // format!("dword ptr [{}+{}+{}]", register.to_string(), stack_val, offset)
                    format!("dword ptr [{}+{}-{}]", register.to_string(), stack_val, offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("dword ptr [rbp{}+{}]", stack_val, offset);
                    }
                    format!("dword ptr [{}{}+{}]", register.to_string(), stack_val, offset)
                }
            }
            AsmAstAssemblyType::Quadword | AsmAstAssemblyType::UnsignedQuadword => {
                if *stack_val == 0 {
                    // DEBUG
                    if self.print_to_console {
                        // print!("qword ptr [{}+{}+{}]", register.to_string(), stack_val, offset);
                        print!("qword ptr [{}+{}-{}]", register.to_string(), stack_val, offset);
                    }
                    // format!("qword ptr [{}+{}+{}]", register.to_string(), stack_val, offset)
                    format!("qword ptr [{}+{}-{}]", register.to_string(), stack_val, offset)
                } else {
                    // DEBUG
                    if self.print_to_console {
                        print!("qword ptr [rbp{}+{}]", stack_val, offset);
                    }
                    format!("qword ptr [{}{}+{}]", register.to_string(), stack_val, offset)
                }
            }

            _ => {
                unimplemented!("Unimplemented type: {:?}", &data_type_size);
            }
        }
    }

    #[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
    #[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
    pub fn emit_asm_ast_operand(&mut self,
        asm_ast_operand: &AsmAstOperand,
        asm_ast_offset: &AsmAstOperand,
        data_type: &DataType,
        assembly_type: &AsmAstAssemblyType)
    {
        match &asm_ast_operand.operand_type {

            AsmAstOperandType::Imm(imm_val) => {
                // DEBUG
                if self.print_to_console {
                    println!("{}", imm_val);
                }
                self.string_buffer.push_str(format!("{}", imm_val).as_str());
            }

            AsmAstOperandType::UnsignedImm(imm_val) => {
                // DEBUG
                if self.print_to_console {
                    println!("{}", imm_val);
                }
                self.string_buffer.push_str(format!("{}", imm_val).as_str());
            }

            AsmAstOperandType::ImmString(imm_val) => {
                // DEBUG
                if self.print_to_console {
                    println!("{}", imm_val);
                }
                self.string_buffer.push_str(format!("{}", imm_val).as_str());
            }

            AsmAstOperandType::FloatImm(imm_val) => {
                // DEBUG
                if self.print_to_console {
                    println!("{}", imm_val);
                }
                // self.string_buffer.push_str(format!("{}", imm_val).as_str());

                let mut float_as_string = format!("{:08X}", imm_val.to_bits());

                // Visual Studio MASM peculiarity: Need to prefix a zero if the literal starts with
                // a alphabetic character!
                if float_as_string.starts_with(&['a', 'b', 'c', 'd', 'e', 'f']) {
                    float_as_string.insert_str(0 , "0");
                }
                if float_as_string.starts_with(&['A', 'B', 'C', 'D', 'E', 'F']) {
                    float_as_string.insert_str(0 , "0");
                }

                // convert the decimal float presentation (e.g. 2.75) to it's
                // IEEE 754 bit pattern representation because MASM can process it
                self.string_buffer.push_str(float_as_string.as_str());
                self.string_buffer.push('h'); // add hex suffix
            }

            AsmAstOperandType::DoubleImm(imm_val) => {

                let mut float_as_string = format!("{:08X}", imm_val.to_bits());

                // Visual Studio MASM peculiarity: Need to prefix a zero if the literal starts with
                // a alphabetic character!
                if float_as_string.starts_with(&['a', 'b', 'c', 'd', 'e', 'f']) {
                    float_as_string.insert_str(0 , "0");
                }
                if float_as_string.starts_with(&['A', 'B', 'C', 'D', 'E', 'F']) {
                    float_as_string.insert_str(0 , "0");
                }

                self.string_buffer.push_str(float_as_string.as_str());
                self.string_buffer.push('h'); // add hex suffix
            }

            AsmAstOperandType::Reg(asm_ast_reg_val) => {
                // HINT: registers defined in asm_ast.rs

                // DEBUG
                if self.print_to_console {
                    println!("[AsmAstASEmitterVisitor::emit_asm_ast_operand] Reg:{}", asm_ast_reg_val);
                }

                let register_for_data_type
                    = asm_ast_reg_val.output_register_matching_datatype(&assembly_type);

                // println!("[MASMEmitterVisitor] register_for_data_type: '{}'", register_for_data_type);

                self.string_buffer.push_str(&register_for_data_type);
            }

            AsmAstOperandType::DerefReg(asm_ast_reg_val) => {
                // let mut string_buffer: String = String::from("deref(");
                // string_buffer.push_str(&asm_ast_reg_val.to_string());
                // string_buffer.push_str(")");

                let mut string_buffer: String = String::new();

                // string_buffer.push_str("    ; DerefReg ---------------------------------------");

                match assembly_type {
                    AsmAstAssemblyType::Byte => {
                        string_buffer.push_str("byte ptr[");
                    }
                    AsmAstAssemblyType::Doubleword => {
                        string_buffer.push_str("dword ptr[");
                    }
                    AsmAstAssemblyType::Quadword => {
                        string_buffer.push_str("qword ptr[");
                    }
                    _ => {
                        panic!("Unhandled type {:?}", &assembly_type);
                    }
                }

                string_buffer.push_str(&asm_ast_reg_val.to_string());

                // DEBUG
                if self.debug {
                    println!("test {:?}", asm_ast_offset);
                    println!("");
                }

                //let offset_value: String;
                //match &asm_ast_offset.operand_type {
//
                //    // AsmAstOperandType::Unknown => {
                //    //     offset_value = self.add_stack_variable(assembly_type, stack_val, register);
                //    // }
//
                //    AsmAstOperandType::Reg(reg_name) => {
                //        offset_value = self.add_stack_variable_with_register_offset(assembly_type, &reg_name, &1i32, register);
                //    }
//
                //    // AsmAstOperandType::Imm(offset) => {
                //    //     offset_value = self.add_stack_variable_with_immediate_offset(assembly_type, &offset, stack_val, register);
                //    // }
//
                //    _ => {
                //        panic!("");
                //    }
                //}
                //string_buffer.push_str(&asm_ast_reg_val.to_string());

                string_buffer.push_str("]");

                // string_buffer.push_str("    ; -------------------------------------------------");

                self.string_buffer.push_str(&string_buffer.to_string());
            }

            AsmAstOperandType::BaseRegWithOffsetAndSize(base_reg, offset_reg, data_type_size) => {

                let mut string_buffer: String = String::new();

                match assembly_type {
                    AsmAstAssemblyType::Byte => {
                        string_buffer.push_str("byte ptr[");
                    }
                    AsmAstAssemblyType::Doubleword => {
                        string_buffer.push_str("dword ptr[");
                    }
                    AsmAstAssemblyType::Quadword => {
                        string_buffer.push_str("qword ptr[");
                    }
                    _ => {
                        panic!("Unhandled type {:?}", &assembly_type);
                    }
                }

                string_buffer.push_str(&format!("{}+{}*{}", base_reg.to_string(), offset_reg.to_string(), data_type_size).to_string());

                string_buffer.push_str("]");

                self.string_buffer.push_str(&string_buffer.to_string());

            }

            AsmAstOperandType::Pseudo(pseudo_val) => {
                // DEBUG
                if self.print_to_console {
                    println!("[AsmAstASEmitterVisitor] pseudo_val: {}", pseudo_val);
                }
                if self.stack_offset_map.contains_key(pseudo_val) {

                    let stack_val = self.stack_offset_map.get(pseudo_val).unwrap();

                    // DEBUG
                    if self.print_to_console {
                        println!("{} => {:?}", pseudo_val, stack_val);
                    }

                    self.string_buffer.push_str(
                        self.add_stack_variable(assembly_type, stack_val, &AsmAstReg::RBP).as_str());
                }
            }

            AsmAstOperandType::PseudoMem(pseudo_val, pseudo_offset) => {
                // DEBUG
                if self.print_to_console {
                    println!("{}", format!("{}", pseudo_val).as_str());
                }

                if self.stack_offset_map.contains_key(pseudo_val) {

                    let stack_val = self.stack_offset_map.get(pseudo_val).unwrap();

                    // DEBUG
                    if self.print_to_console {
                        println!("{} => {:?}", pseudo_val, stack_val);
                    }

                    self.string_buffer.push_str(
                        self.add_stack_variable_with_offset(assembly_type, stack_val, pseudo_offset, &AsmAstReg::RBP).as_str());
                }
            }

            AsmAstOperandType::DirectGetAddress(symbol_val) => {

                match data_type {
                    DataType::DataTypeFloat => {
                        self.string_buffer.push_str(" dword ptr ");
                    }
                    DataType::DataTypeDouble => {
                        self.string_buffer.push_str(" qword ptr ");
                    }
                    _ => {
                        //panic!("[ASM_AST_EMITTER_VISITOR] data_type: {}", data_type);
                        match assembly_type {
                            AsmAstAssemblyType::Float | AsmAstAssemblyType::Doubleword => {
                                self.string_buffer.push_str(" dword ptr ");
                            }
                            AsmAstAssemblyType::Double | AsmAstAssemblyType::Quadword => {
                                self.string_buffer.push_str(" qword ptr ");
                            }
                            _ => {
                                panic!();
                            }
                        }
                    }
                }

                let val = symbol_val;

                self.string_buffer.push_str(" [");
                self.string_buffer.push_str(val);
                self.string_buffer.push_str("] ");
                self.string_buffer.push_str("; Biene Mayo");
            }

            AsmAstOperandType::Memory(register, stack_offset) => {

                let value_as_string;

                match &asm_ast_offset.operand_type {
                    AsmAstOperandType::Reg(reg_name) => {
                        value_as_string =
                            self.add_stack_variable_with_register_offset(
                                assembly_type, &reg_name, stack_offset, register);
                    }
                    AsmAstOperandType::Imm(offset) => {
                        value_as_string =
                            self.add_stack_variable_with_immediate_offset(
                                assembly_type, &offset, stack_offset, register);
                    }
                    AsmAstOperandType::FloatImm(offset) => {
                        value_as_string =
                            self.add_stack_variable_with_immediate_offset_float(
                                assembly_type, &offset, stack_offset, register);
                    }
                    AsmAstOperandType::Struct(offset) => {
                         value_as_string =
                            self.add_stack_variable(
                                assembly_type, stack_offset, register);
                    }
                    AsmAstOperandType::Unknown => {
                        value_as_string =
                            self.add_stack_variable(
                                assembly_type, stack_offset, register);
                    }
                    _ => {
                        panic!("");
                    }
                }

                // DEBUG
                // println!("[ASM MASM Emitter] '{}'", &value_as_string);

                self.string_buffer.push_str(&value_as_string);
            }

            AsmAstOperandType::ComparisonType(comparison_type_val) => {
                // DEBUG
                if self.print_to_console {
                    print!("{}", comparison_type_val.to_lowercase());
                }
                self.string_buffer.push_str(format!("{}", comparison_type_val.to_lowercase()).as_str());
            }

            AsmAstOperandType::Label(label_val) => {
                // DEBUG
                if self.print_to_console {
                    print!("{}", label_val);
                }
                self.string_buffer.push_str(format!("{}", label_val).as_str());
            }

            _ => {
                panic!("{}", format!("Unhandled AsmAstOperandType {:?}!\n",
                    asm_ast_operand.operand_type).as_str());
            }
        }
    }

    pub fn visit_imports(&mut self) {

        // Libraries
        //
        //

        self.string_buffer.push_str("includelib kernel32.lib\n");
        self.string_buffer.push_str("includelib user32.lib\n");
        self.string_buffer.push_str("includelib ucrt.lib\n");
        self.string_buffer.push_str("includelib vcruntime.lib\n"); // needed for memset! AI told me! I do not know why this is required!
        self.string_buffer.push_str("includelib opengl32.lib\n");
        self.string_buffer.push_str("includelib Glu32.lib\n");

        // extern functions to call
        //
        //

        // insert empty line
        // println!("");
        self.string_buffer.push_str("\n");

        // 32_BIT
        // println!("ExitProcess PROTO, dwExitCode:DWORD");
        // self.string_buffer.push_str("\n");
        // self.string_buffer.push_str("ExitProcess PROTO, dwExitCode:DWORD\n");

        // UCRT calls
        // if these calls are inserted, you need to link againts all the libs
        // link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO /ENTRY:main /OUT:build\main.exe /SUBSYSTEM:CONSOLE kernel32.lib user32.lib gdi32.lib winspool.lib comdlg32.lib advapi32.lib shell32.lib ole32.lib oleaut32.lib uuid.lib odbc32.lib odbccp32.lib ucrt.lib build\main.obj >NUL 2>&1
        self.string_buffer.push_str("extern putchar: proc\n");
        self.string_buffer.push_str("extern getchar: proc\n");
        self.string_buffer.push_str("extern fopen: proc\n");
        self.string_buffer.push_str("extern malloc: proc\n");
        self.string_buffer.push_str("extern memset: proc\n");
        //self.string_buffer.push_str("extern fabs: proc\n"); // could not call this!?! Did not work! MASM outputs syntax error!
        self.string_buffer.push_str("extern sinf: proc\n");

        // WinAPI calls
        // extern GetStdHandle: proc
        self.string_buffer.push_str("extern CreateFileA: proc\n");
        self.string_buffer.push_str("extern OpenFile: proc\n");
        self.string_buffer.push_str("extern WriteFile: proc\n");
        self.string_buffer.push_str("extern ReadFile: proc\n");
        // extern ReadFile: proc
        self.string_buffer.push_str("extern ExitProcess: proc\n");

        // Win32 API UI calls
        self.string_buffer.push_str("extern GetModuleHandleW:PROC\n");
        self.string_buffer.push_str("extern LoadCursorW:PROC\n");
        self.string_buffer.push_str("extern LoadIconW:PROC\n");
        self.string_buffer.push_str("extern RegisterClassExW:PROC\n");
        // self.string_buffer.push_str("extern RegisterClassW:PROC\n");
        self.string_buffer.push_str("extern UnregisterClassW:PROC\n");
        // self.string_buffer.push_str("extern CreateWindowEx:PROC\n");
        self.string_buffer.push_str("extern CreateWindowExW:PROC\n");
        self.string_buffer.push_str("extern DestroyWindow:PROC\n");
        self.string_buffer.push_str("extern ShowWindow:PROC\n");
        self.string_buffer.push_str("extern UpdateWindow:PROC\n");
        self.string_buffer.push_str("extern DefWindowProcW:PROC\n");
        self.string_buffer.push_str("extern PostQuitMessage:PROC\n");
        self.string_buffer.push_str("extern GetMessageW:PROC\n");
        self.string_buffer.push_str("extern PeekMessageW:PROC\n");
        self.string_buffer.push_str("extern TranslateMessage:PROC\n");
        self.string_buffer.push_str("extern DispatchMessageW:PROC\n");
        self.string_buffer.push_str("extern GetLastError:PROC\n");
        self.string_buffer.push_str("extern GetDC:PROC\n");
        self.string_buffer.push_str("extern ReleaseDC:PROC\n");

        // Win32 GDI
        self.string_buffer.push_str("extern ChoosePixelFormat:PROC\n");
        self.string_buffer.push_str("extern SetPixelFormat:PROC\n");
        self.string_buffer.push_str("extern SwapBuffers:PROC\n");

        // wgl
        self.string_buffer.push_str("extern wglCreateContext:PROC\n");
        self.string_buffer.push_str("extern wglMakeCurrent:PROC\n");

        // gl
        self.string_buffer.push_str("extern glViewport:PROC\n");
        self.string_buffer.push_str("extern glMatrixMode:PROC\n");
        self.string_buffer.push_str("extern glLoadIdentity:PROC\n");
        self.string_buffer.push_str("extern glShadeModel:PROC\n");
        self.string_buffer.push_str("extern glClearColor:PROC\n");
        self.string_buffer.push_str("extern glClearDepth:PROC\n");
        self.string_buffer.push_str("extern glClear:PROC\n");
        self.string_buffer.push_str("extern glEnable:PROC\n");
        self.string_buffer.push_str("extern glDepthFunc:PROC\n");
        self.string_buffer.push_str("extern glHint:PROC\n");
        self.string_buffer.push_str("extern glLineWidth:PROC\n");
        self.string_buffer.push_str("extern glVertex2f:PROC\n");
        self.string_buffer.push_str("extern glBegin:PROC\n");
        self.string_buffer.push_str("extern glEnd:PROC\n");
        self.string_buffer.push_str("extern glTranslatef:PROC\n");
        self.string_buffer.push_str("extern glGenTextures:PROC\n");
        self.string_buffer.push_str("extern glBindTexture:PROC\n");
        self.string_buffer.push_str("extern glTexImage2D:PROC\n");

        // glu
        self.string_buffer.push_str("extern gluPerspective:PROC\n");
        self.string_buffer.push_str("extern gluLookAt:PROC\n");

        // glew
        self.string_buffer.push_str("extern glewInit:PROC\n");
    }

    // non-util, implementation functions
    //
    //

    pub fn visit_data_section(&mut self, data_section: &mut Vec<Box<AsmAstInstruction>>) {

        self.string_buffer.push_str("\n");
        self.string_buffer.push_str("    .data\n");

        for i in 0..data_section.len() {

            let asm_ast_instruction = &data_section[i];

            // DEBUG
            if self.debug {
                println!("[ASM_AST_VISITOR] asm_ast_instruction: {:?}", asm_ast_instruction);
            }

            match asm_ast_instruction.instruction_type {

                AsmAstInstructionType::GlobalConstantDeclaration => {

                    // src - the name of the constant
                    //
                    let src_asm_ast_operand: &AsmAstOperand = &asm_ast_instruction.src;
                    let asm_ast_operand_type: &AsmAstOperandType = &src_asm_ast_operand.operand_type;
                    let mut src_data = String::new();
                    match asm_ast_operand_type {
                        AsmAstOperandType::ImmString(string_val) => {
                            src_data = string_val.clone();
                        }
                        _ => {
                            todo!();
                        }
                    }

                    // dst - the value of the data constant
                    //
                    let dst_asm_ast_operand: &AsmAstOperand = &asm_ast_instruction.dst;
                    let asm_ast_operand_type: &AsmAstOperandType = &dst_asm_ast_operand.operand_type;
                    let mut dst_data = String::new();
                    match asm_ast_operand_type {
                        AsmAstOperandType::ImmString(string_val) => {
                            dst_data = String::from(rem_first_and_last(&string_val));
                            // if the content/data is wrapped in L(...), create a
                            // 2 byte aligned wide string constant
                            // otherwise create a ASCII byte string

                            if dst_data.starts_with("L(") {

                                //let (idx, _) = dst_data.char_indices().rev().nth(0).unwrap();
                                let idx = dst_data.len()-1;
                                let slice = &dst_data[2..idx];

                                self.string_buffer.push_str("align 2\n");
                                self.string_buffer.push_str(src_data.as_str());
                                self.string_buffer.push_str(" DW ");
                                let mut cnt = 0;
                                for c in slice.chars() {
                                    if cnt > 0 {
                                        self.string_buffer.push(',');
                                    }
                                    self.string_buffer.push('\'');
                                    self.string_buffer.push(c);
                                    self.string_buffer.push('\'');
                                    cnt = cnt + 1;
                                }
                                self.string_buffer.push_str(", 00h\n");

                            } else {

                                // zero terminate the string but do not add any newline
                                self.string_buffer.push_str("align 1\n");
                                self.string_buffer.push_str(src_data.as_str());
                                self.string_buffer.push_str(" DB '");
                                self.string_buffer.push_str(format!("{}", dst_data).as_str());
                                self.string_buffer.push_str("', 00h\n");

                            }
                        }
                        AsmAstOperandType::FloatImm(float_imm_value) => {

                            //dst_data = format!("{:.1}", float_imm_value);
                            dst_data = format!("{:.8}", float_imm_value); //.trim_right_matches(|c| c == '0' || c == '.').to_string();

                            self.string_buffer.push_str("align 2\n");
                            self.string_buffer.push_str(src_data.as_str());
                            self.string_buffer.push_str(" REAL4 ");
                            self.string_buffer.push_str(dst_data.as_str());
                            self.string_buffer.push_str("\n");

                        }
                        AsmAstOperandType::DoubleImm(double_imm_value) => {

                            dst_data = format!("{:.1}", double_imm_value);

                            self.string_buffer.push_str("align 2\n");
                            self.string_buffer.push_str(src_data.as_str());
                            self.string_buffer.push_str(" REAL8 ");
                            self.string_buffer.push_str(dst_data.as_str());
                            self.string_buffer.push_str("\n");

                        }
                        _ => {
                            todo!("[AsmAstASEmitterVisitor] handle: {:?}", asm_ast_operand_type);
                        }
                    }
                }

                _ => {
                    todo!();
                }
            }
        }

        //// for testing Win32 API windows
        //self.string_buffer.push_str("; UTF-16LE Unicode string (\"MyClass\" + null terminator)\n");
        //self.string_buffer.push_str("align 2 ; needs to be 2 byte aligned otherwise windows functions fail\n");
        //self.string_buffer.push_str("szClassName dw 'M','y','C','l','a','s','s', 0\n");
    }

    pub fn visit_asm_ast_program(&mut self, asm_ast_program: &mut AsmAstProgram) {
        // println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_program()]");

        // page 43
        //println!(".section .note.GNU-stack,\"\",@progbits");

        // 32_BIT 32-BIT
        // 32-bit assembly
        let use_32_bit = false;
        if use_32_bit {

            // 32_BIT
            // println!("    .386");
            self.string_buffer.push_str("    .386\n");
            // println!("    .model flat, stdcall");
            self.string_buffer.push_str("    .model flat, stdcall\n");
            // println!("    .stack 4096");
            self.string_buffer.push_str("    .stack 4096\n");
        }

        // code segment 64_BIT 64-BIT
        //
        //

        // println!("    .code");
        self.string_buffer.push_str("\n");
        self.string_buffer.push_str("    .code\n");

        // iterate over all functions
        for i in 0..asm_ast_program.functions.len() {

            // insert empty line to separate functions
            // println!("");
            self.string_buffer.push_str("\n");

            let instr = &mut asm_ast_program.functions[i];
            match instr {
                AsmAstFunctionElement(function) => {
                    self.visit_asm_ast_function(function);
                }
                InlineAssemblyElement(inline_assembly) => {
                    self.string_buffer.push_str("\n\n");
                    self.string_buffer.push_str(&inline_assembly.code);
                    self.string_buffer.push_str("\n\n");
                }
            }
        }

        // //
        // // terminate the process after main()
        // //

        // println!("    INVOKE ExitProcess, eax");
        // self.string_buffer.push_str("    INVOKE ExitProcess, eax\n");

        // println!("{} ENDP", "main");
        // self.string_buffer.push_str(format!("{} ENDP\n", "main").as_str());

        //
        // declare END (of application) along with declare start symbol (??? is that true?)
        //

        // 32_BIT
        // println!("END main ; specify the program's entry point");
        // self.string_buffer.push_str("\n");
        // self.string_buffer.push_str("END main ; specify the program's entry point\n");

        // 64_BIT 64-BIT (END of application (without specifying any main entry point because this has nothing to do with main but is the end of the compilation unit))
        // println!("END");
        self.string_buffer.push_str("\n");
        self.string_buffer.push_str("END\n");
    }

    pub fn visit_asm_ast_function(&mut self, asm_ast_function: &mut AsmAstFunction) {
        // println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_function()] name={}", asm_ast_function.name);

        self.stack_size = self.stack_size + 1;

        // // page 43
        // println!(".globl {}", asm_ast_function.name);
        // println!("{}:", asm_ast_function.name);

        // // page 43
        // println!("pushq %rbp"); // see page 30, old base pointer is pushed to stack so that it can be restored by a ret instruction
        // println!("movq %rsp, %rbp"); // see page 30, let the stack pointer register point to the new top of the stack

        // Irvine, page 323
        // println!("{} PROC", asm_ast_function.name);
        self.string_buffer.push_str("\n\n\n\n");
        self.string_buffer.push_str(format!("{} PROC\n", asm_ast_function.name).as_str());

        // Prelude
        //
        //

        self.string_buffer.push_str("\n    ; prelude - create stack frame\n");

        // 32_BIT
        // self.string_buffer.push_str("    push ebp ; save base of current stack frame to restore it later\n"); // save base of current stack frame to restore it later

        // 64_BIT
        self.string_buffer.push_str("    push rbp ; save base of current stack frame to restore it later\n"); // save base of current stack frame to restore it later
        self.string_buffer.push_str("    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)\n"); // set new base of new stack frame (to current stack pointer)

        // 64_BIT shadow register area so that Win32, Win64 functions can be called
        // self.string_buffer.push_str("    sub rsp, 8*32 ; allocate shadow register area (32 Byte)");
        // self.string_buffer.push_str("    sub rsp, 8 * 7 ; allocate shadow register area + 2 QWORDs for stack alignment");

        let instruction_count = asm_ast_function.body.len();
        for i in 0..instruction_count {
            let asm_ast_instruction = asm_ast_function.body[i].as_ref();

            // DEBUG
            if self.debug {
                println!("[AsmAstASEmitterVisitor] instr: {:?}", asm_ast_instruction);
            }

            self.visit_asm_ast_instruction(&mut asm_ast_instruction.clone(),
                asm_ast_function.stack_frame_size);
        }

        // look at the last instruction, if it is not RET, add a RET
        let last_instruction = asm_ast_function.body[asm_ast_function.body.len()-1].as_ref();
        if last_instruction.instruction_type != AsmAstInstructionType::Ret {

            // why was this disabled?
            //
            // If a function with a completely empty body is defined, the
            // cleanup of the stack is required because a non-empty stack frame
            // is created as acording to Nora Sandler, the parameters are moved
            // from the registers onto the stack. This stack frame has to be
            // destroyed / cleaned up

            // Irvine, page 323
            //println!("    pop ebp");
            //println!("    add esp, {:?}", asm_ast_function.stack_frame_size);

            // ; epilog - restore stack pointer

            // println!("\n    ; epilog - restore stack pointer");
            // println!("    mov rsp, rbp");
            // println!("    pop rbp");

            // ; epilog - restore stack pointer

            self.string_buffer.push_str("\n");
            self.string_buffer.push_str("    ; epilog - restore stack pointer\n");
            self.string_buffer.push_str("    mov rsp, rbp\n");
            self.string_buffer.push_str("    pop rbp\n");

            // Add automatic ret in case the user forgot to add a return statement
            //
            //

            //println!("    ret");
            self.string_buffer.push_str("    ret\n");
        }

        // println!("{} ENDP", asm_ast_function.name);
        self.string_buffer.push_str(format!("{} ENDP\n", asm_ast_function.name).as_str());

        self.stack_size = self.stack_size - 1;
    }

    fn emit_mov_instruction(&mut self, asm_ast_instruction: &AsmAstInstruction) {

        // DEBUG - output the asm_ast_instruction
        if self.debug {
            println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_instruction()]");
            println!("---------------------------------------..................................");
            println!("asm_ast_instruction: {:?}", asm_ast_instruction);
        }

        //// DEBUG - output asm_ast_instruction given fixed id
        //if asm_ast_instruction.id == 999 {
        //    println!("[ASM_AST_EMITTER_VISITOR] test");
        //}

        // ASSERT - need data types for generating instructions
        assert_ne!(asm_ast_instruction.assembly_type,
            AsmAstAssemblyType::Unknown,
            "\n\n[ERROR] asm_ast_instruction.id: {}, {:?} has data type (assembly_type) unknown",
            asm_ast_instruction.id,
            asm_ast_instruction);

        if self.debug {
            println!("[AsmAstASEmitterVisitor] id: {}, src_data_type: {:?}, dst_data_type: {:?}",
                asm_ast_instruction.id,
                asm_ast_instruction.src_data_type,
                asm_ast_instruction.dst_data_type);
        }

        let mut need_sse2: bool = false;

        match &asm_ast_instruction.dst.operand_type {
            AsmAstOperandType::Reg(dst_register) => {
                if dst_register.is_sse2() {
                    need_sse2 = true;
                }
            }
            _ => {
                //todo!("handle: {:?}", asm_ast_instruction.dst.operand_type);
                //self.string_buffer.push_str("    mov ");
            }
        }
        match &asm_ast_instruction.src.operand_type {
            AsmAstOperandType::Reg(src_register) => {
                if src_register.is_sse2() {
                    need_sse2 = true;
                }
            }
            _ => {
                //todo!("handle: {:?}", asm_ast_instruction.dst.operand_type);
                //self.string_buffer.push_str("    mov ");
            }
        }

        if need_sse2 {
            if asm_ast_instruction.dst_data_type == DataType::DataTypeFloat {
                self.string_buffer.push_str("    movss ");
            } else if asm_ast_instruction.dst_data_type == DataType::DataTypeDouble {
                self.string_buffer.push_str("    movsd ");
            } else {
                //self.string_buffer.push_str("    mov ");
                println!("[AsmAstASEmitterVisitor] asm_ast_instruction: {:?}", asm_ast_instruction);
                todo!("[AsmAstASEmitterVisitor] dst_data_type: {}", asm_ast_instruction.dst_data_type);
            }
        } else {
            self.string_buffer.push_str("    mov ");
        }

        // DEBUG
        if self.debug {
            println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_instruction()] destination");
        }

        // destination
        self.emit_asm_ast_operand(
            &asm_ast_instruction.dst,
            &asm_ast_instruction.offset,
            &asm_ast_instruction.data_type,
            &asm_ast_instruction.assembly_type);
        self.string_buffer.push_str(", ");

        // DEBUG
        if self.debug {
            println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_instruction()] source");
        }

        // source
        self.emit_asm_ast_operand(
            &asm_ast_instruction.src,
            &asm_ast_instruction.offset,
            &asm_ast_instruction.data_type,
            &asm_ast_instruction.assembly_type); // use for stack space reservation

        // comment
        self.string_buffer.push_str(format!("    ; asm_ast_instruction.id: '{}'", asm_ast_instruction.id).as_str());
        self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());

        // newline
        self.string_buffer.push_str("\n");
    }

    #[allow(unreachable_code)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
    #[allow(unreachable_patterns)] // still under development, so enums will be extended and the match should catch unhandled options so the catch-all case needs to stay even if it throws warnings
    pub fn visit_asm_ast_instruction(&mut self,
        asm_ast_instruction: &mut AsmAstInstruction,
        stack_frame_size: i32)
    {
        // DEBUG
        if self.debug {
            println!("[AsmAstMasmEmitterVisitor::visit_asm_ast_instruction()] instruction={:?}",
                asm_ast_instruction);
        }

        // // DEBUG
        // if asm_ast_instruction.id == 28 {
        //     println!("asm_ast_instruction: {:?}", asm_ast_instruction);
        // }

        // DEBUG
        if self.debug {
            println!("\n");
            println!("[ASM_AST_MASM_EMITTER_VISITOR] asm_ast_instruction id: {}, {:?}",
                asm_ast_instruction.id, asm_ast_instruction);
        }

        match asm_ast_instruction.instruction_type {

            AsmAstInstructionType::Mov => {
                self.emit_mov_instruction(asm_ast_instruction);
            }

            AsmAstInstructionType::ReturnMov => {
                let type_value = asm_ast_instruction.assembly_type.clone();
                match &type_value {
                    AsmAstAssemblyType::Struct(struct_decl) => {
                        assert_ne!(struct_decl.size_in_byte, 0);
                        if struct_decl.size_in_byte > 8 {
                            // https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-180#return-values
                            todo!("Implement struct return via allocated memory for large structs!");
                        } else {
                            // panic!();
                            //self.emit_mov_instruction(asm_ast_instruction);

                            // asdf

                            self.string_buffer.push_str("    mov ");
                            // destination
                            self.emit_asm_ast_operand(
                                &asm_ast_instruction.dst,
                                &asm_ast_instruction.offset,
                                &DataType::DataTypeLong,
                                &AsmAstAssemblyType::Quadword);
                            self.string_buffer.push_str(", ");
                            // source
                            let mut asm_ast_operand = AsmAstOperand::new();
                            asm_ast_operand.operand_type = AsmAstOperandType::Struct(12);
                            asm_ast_instruction.offset = asm_ast_operand;
                            self.emit_asm_ast_operand(
                                &asm_ast_instruction.src,
                                &asm_ast_instruction.offset,
                                &asm_ast_instruction.data_type,
                                &asm_ast_instruction.assembly_type); // use for stack space reservation

                            // comment
                            self.string_buffer.push_str(format!("    ; asm_ast_instruction.id: '{}'", asm_ast_instruction.id).as_str());
                            self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());

                            // newline
                            self.string_buffer.push_str("\n");
                        }
                    }
                    _ => {
                        self.emit_mov_instruction(asm_ast_instruction);
                    }
                }
            }

            AsmAstInstructionType::Movsx => {

                assert_ne!(asm_ast_instruction.assembly_type, AsmAstAssemblyType::Unknown);

                let dest_assembly_type: AsmAstAssemblyType;
                let src_assembly_type: AsmAstAssemblyType;

                {
                    let st = self.type_system.borrow_mut();
                    dest_assembly_type = AsmAstAssemblyType::from_data_type(&asm_ast_instruction.dst_data_type, &st);
                    src_assembly_type = AsmAstAssemblyType::from_data_type(&asm_ast_instruction.src_data_type, &st);
                }

                // statement
                self.string_buffer.push_str("    movsx ");
                self.emit_asm_ast_operand(
                    &asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &dest_assembly_type
                );
                self.string_buffer.push_str(", ");
                self.emit_asm_ast_operand(
                    &asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &src_assembly_type
                );

                // comment
                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());
                }

                // newline
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Push => {
                // print!("    push ");
                self.string_buffer.push_str("    push ");
                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);

                // comment
                // print!("{}", asm_ast_instruction.comment);
                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());
                }

                // newline
                // println!("");
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Unary => {

                let mut mnemonic = String::new();

                match &asm_ast_instruction.unary_operator {
                    AsmAstUnaryOperator::Neg => {
                        panic!("");
                    }
                    AsmAstUnaryOperator::Not => {

                        // println!("[AsmAstMasmEmitterVisitor] asm_ast_instruction:{:?}",
                        //     asm_ast_instruction);

                        // https://stackoverflow.com/questions/13844115/how-are-booleans-notted-in-assembly

                        // https://web.itu.edu.tr/kesgin/mul06/intel/instr/sete_setz.html

                        self.string_buffer.push_str("    ; boolean negation -------------------------------------------------\n");

                        // Strategy: clear register and load boolean value into it
                        // execute the instruction 'test' which sets the Zero flag if the register contains zero
                        // Exeute (8-bit) instruction setz which setz zero into register if the zero flag is set
                        //
                        // xor r10, r10
                        // mov r10d, dword ptr [rbp+-4]
                        // test r10d, r10d
                        // setz r10b
                        // mov dword ptr [rbp+-8], r10d

                        // XOR
                        self.string_buffer.push_str(format!("    xor r15, r15\n").as_str());

                        // MOV
                        self.string_buffer.push_str(format!("    mov ").as_str());
                        self.emit_asm_ast_operand(&AsmAstOperand { operand_type: AsmAstOperandType::Reg(AsmAstReg::R15) },
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str("\n");

                        // TEST (32-Bit)
                        self.string_buffer.push_str(format!("    test ").as_str());
                        self.emit_asm_ast_operand(&AsmAstOperand { operand_type: AsmAstOperandType::Reg(AsmAstReg::R15) },
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&AsmAstOperand { operand_type: AsmAstOperandType::Reg(AsmAstReg::R15) },
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str("\n");

                        // SETZ (8-Bit)
                        self.string_buffer.push_str(format!("    setz ").as_str());
                        self.emit_asm_ast_operand(&AsmAstOperand { operand_type: AsmAstOperandType::Reg(AsmAstReg::R15) },
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Byte
                        );
                        self.string_buffer.push_str("\n");

                        // MOV
                        self.string_buffer.push_str(format!("    mov ").as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&AsmAstOperand { operand_type: AsmAstOperandType::Reg(AsmAstReg::R15) },
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Doubleword
                        );
                        self.string_buffer.push_str("\n");

                        self.string_buffer.push_str("    ; ------------------------------------------------------------------\n");
                    }
                    AsmAstUnaryOperator::Increment => {
                        mnemonic = "inc".to_string();
                        self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                    }
                    AsmAstUnaryOperator::Decrement => {
                        mnemonic = "dec".to_string();
                        self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                    }
                    AsmAstUnaryOperator::AddAssignment => {
                        mnemonic = "add".to_string();
                        self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                    }
                    AsmAstUnaryOperator::SubAssignment => {
                        mnemonic = "sub".to_string();
                        self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                    }
                    AsmAstUnaryOperator::MulAssignment => {

                        // println!("asm_ast_instruction: {:?}", asm_ast_instruction);

                        match asm_ast_instruction.src_2.operand_type {

                            AsmAstOperandType::Imm(immediate_value) => {
                                // mnemonic = "mul".to_string();
                                mnemonic = "imul".to_string();
                                self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());

                                // destination (register)

                                // self.string_buffer.push_str(", ");
                                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                                    &asm_ast_instruction.data_type,
                                    &asm_ast_instruction.assembly_type);
                                self.string_buffer.push_str(", ");
                                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                                    &asm_ast_instruction.data_type,
                                    &asm_ast_instruction.assembly_type);
                                self.string_buffer.push_str(", ");
                                self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                                    &asm_ast_instruction.data_type,
                                    &asm_ast_instruction.assembly_type);
                            }

                            _ => {
                                mnemonic = "mul".to_string();
                                // mnemonic = "imul".to_string();
                                self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());
                                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                                    &asm_ast_instruction.data_type,
                                    &asm_ast_instruction.assembly_type);
                                self.string_buffer.push_str(", ");
                                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                                    &asm_ast_instruction.data_type,
                                    &asm_ast_instruction.assembly_type);
                            }
                        }
                    }
                    _ => {
                        panic!("{}", format!("Unhandled AsmAstInstructionType {:?}!\n", asm_ast_instruction.unary_operator).as_str());
                    }
                }

                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Binary => {

                // This binary was generated inside: asm_ast_conversion_visitor

                let mut instruction: String = String::new();

                match asm_ast_instruction.binary_operator {
                    AsmAstBinaryOperator::LogicalAnd => { // logical AND: '&&'
                        instruction = String::from("and");
                        self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str("\n");
                    }
                    AsmAstBinaryOperator::And => { // bitwise AND: '&'
                        instruction = String::from("and");
                        self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str("\n");
                    }
                    AsmAstBinaryOperator::Or => {
                        instruction = String::from("or");
                        self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src_2, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str("\n");
                    }
                    AsmAstBinaryOperator::Add => {

                        if asm_ast_instruction.data_type == DataType::DataTypeFloat {

                            instruction = String::from("addss");
                            self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                            self.emit_asm_ast_operand(&asm_ast_instruction.src_2, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str(", ");
                            self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str("\n");

                        } else if asm_ast_instruction.data_type == DataType::DataTypeDouble {

                            panic!();

                        } else {

                            instruction = String::from("add");
                            self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                            self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str(", ");
                            self.emit_asm_ast_operand(&asm_ast_instruction.src_2, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str("\n");

                        }

                    }
                    AsmAstBinaryOperator::Subtract => {

                        if asm_ast_instruction.data_type == DataType::DataTypeFloat {

                            instruction = String::from("subss");
                            self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                            self.emit_asm_ast_operand(&asm_ast_instruction.src_2, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str(", ");
                            self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str("\n");

                        } else if asm_ast_instruction.data_type == DataType::DataTypeDouble {

                            panic!();

                        } else {

                            instruction = String::from("sub");
                            self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                            self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },&asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str(", ");
                            self.emit_asm_ast_operand(&asm_ast_instruction.src_2, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                            self.string_buffer.push_str("\n");

                        }

                    }
                    AsmAstBinaryOperator::LeftShift => {
                        //instruction = String::from("shl"); // logic, shifts in zero
                        instruction = String::from("sal"); // arithmetic, shifts in zero
                        self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, // no offset
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Byte); // has to be the byte part (xl) of the register!!!!!!
                        self.string_buffer.push_str("\n");
                    }
                    AsmAstBinaryOperator::RightShift => {
                        //instruction = String::from("shr"); // logic, shifts in zero
                        instruction = String::from("sar"); // arithmetic, shifts in the sign bit
                        self.string_buffer.push_str(format!("    {} ", instruction).as_str());
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, // no offset
                            &asm_ast_instruction.data_type,
                            &AsmAstAssemblyType::Byte); // has to be the byte part (xl) of the register!!!!!!
                        self.string_buffer.push_str("\n");
                    }
                    _ => {
                        todo!("Handle: '{:?}'", asm_ast_instruction);
                    }
                }
            }

            AsmAstInstructionType::Break => {
                // println!("[AsmAstMASMEmitterVisitor::AsmAstInstructionType::Break]");
                // println!("asm_ast_instruction: {:?}", asm_ast_instruction);

                match &asm_ast_instruction.dst.operand_type {
                    AsmAstOperandType::Label(destination_label) => {
                        if destination_label.len() == 0 {
                            panic!("Need destination label!")
                        }
                    }
                    _ => {
                        panic!("Need destination label!")
                    }
                }

                // // jmp while_42_end_label
                // self.string_buffer.push_str("    break\n");

                self.string_buffer.push_str("    jmp");
                self.string_buffer.push_str(" ");
                self.emit_asm_ast_operand(
                    &asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Ret => {
                //self.visit_tacky_return(&mut asm_ast_function, asm_ast_instruction);

                // // page 44
                // println!("movq %rbp, %rsp"); // see page 30, old base pointer is pop from stack to remove stack frame
                // println!("popq %rbp"); // see page 30, let the stack pointer register point to the old top of the stack
                // println!("ret");

                // When translating this with godbolt, there is a add, rsp at the end of the function call

                // int sub(int a, int b);
                // int add(int a, int b);
                //
                // int main() {
                //     int a = sub(10, 5);
                //     return 0;
                // }
                //
                // int sub(int a, int b) {
                //     return 0;
                // }

                //println!("    add, rsp, {:?}", stack_frame_size);

                // // Irvine, page 323
                // println!("    add esp, {:?} ; restore stack pointer to old stack frame top", stack_frame_size);
                // self.string_buffer.push_str(format!("    add esp, {:?} ; restore stack pointer to old stack frame top\n", stack_frame_size).as_str());

                // // 32_bit
                // println!("    pop ebp ; restore old base pointer of old stack frame");
                // self.string_buffer.push_str("    pop ebp ; restore old base pointer of old stack frame\n");

                // // 64_bit
                // println!("    pop rbp ; restore old base pointer of old stack frame");
                // self.string_buffer.push_str("    pop rbp ; restore old base pointer of old stack frame\n");

                // ; epilog - restore stack pointer
                self.string_buffer.push_str("\n    ; epilog - restore stack pointer\n");
                self.string_buffer.push_str("    mov rsp, rbp\n");
                self.string_buffer.push_str("    pop rbp\n");

                // from the main function (where self.stack_size is 0),
                // do not execute a ret instruction so that the generated line
                // "INVOKE ExitProcess, eax" will execute for save process termination
                if self.stack_size != 0 {
                    self.string_buffer.push_str("\n    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)\n");
                    self.string_buffer.push_str("    ret\n");
                }
            }

            AsmAstInstructionType::Cdq => {
                self.string_buffer.push_str("    cdq\n");
            }

            AsmAstInstructionType::Div | AsmAstInstructionType::Mod => {

                // DEBUG
                if self.debug {
                    println!("[AsmAstMASMEmitterVisitor::AsmAstInstructionType::Div] asm_ast_instruction: {:?}", asm_ast_instruction);
                }

                // example:
                // e.g. in a = 100 / 10,
                //
                // divisor (10) is expected as parameter (reg or memory)
                // parameter (reg or memory) needs to be divisor
                // then use 10 (= divisor)
                //
                // dividend (100) is expected in EDX:EAX or EAX only
                //
                // result is in EDX:EAX
                // EAX - the quotient
                // EDX - the remainder

                // IDIV - Signed Integer Divide
                // DIV  - Unsigned Integer Divide

                // DEBUG
                if self.debug {
                    println!("[EmitterVisitor] asm_ast_instruction: {:?}", asm_ast_instruction);
                    //println!("[EmitterVisitor] asm_ast_instruction.dst: {:?}", asm_ast_instruction.dst);
                }

                match asm_ast_instruction.assembly_type {

                    AsmAstAssemblyType::Byte |
                    AsmAstAssemblyType::Word |
                    AsmAstAssemblyType::Doubleword |
                    AsmAstAssemblyType::Quadword => {
                        // idiv mnemonic for signed data types
                        self.string_buffer.push_str("    idiv ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str("\n");
                    }

                    AsmAstAssemblyType::UnsignedByte |
                    AsmAstAssemblyType::UnsignedWord |
                    AsmAstAssemblyType::UnsignedDoubleword |
                    AsmAstAssemblyType::UnsignedQuadword => {

                        // Unsigned divide EDX:EAX by r/m32, with result stored in EAX := Quotient, EDX := Remainder.

                        // INPUT: expects dividend in EDX:EAX. This is the reason why div has only one parameter,
                        // which is the divisor

                        // div mnemonic for signed data types
                        self.string_buffer.push_str("    div ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str("\n");
                    }

                    AsmAstAssemblyType::Float => {
                        self.string_buffer.push_str("    divss ");

                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);

                        self.string_buffer.push_str("\n");
                    }

                    AsmAstAssemblyType::Double => {
                        self.string_buffer.push_str("    divsd ");

                        self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(&asm_ast_instruction.src, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);

                        self.string_buffer.push_str("\n");
                    }

                    _ => {
                        todo!("Handle type. asm_ast_instruction.assembly_type: {:?}",
                            asm_ast_instruction.assembly_type);
                    }
                }
            }

            AsmAstInstructionType::Mul => {

                // println!("\n\n");
                // println!("{:?}", asm_ast_instruction);

                match asm_ast_instruction.assembly_type {
                    AsmAstAssemblyType::Float => {
                        self.string_buffer.push_str("    mulss ");
                        self.emit_asm_ast_operand(
                            &asm_ast_instruction.dst,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                        self.string_buffer.push_str(", ");
                        self.emit_asm_ast_operand(
                            &asm_ast_instruction.src,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                    }
                    AsmAstAssemblyType::Double => {
                        todo!()
                    }
                    _ => {
                        self.string_buffer.push_str("    mul ");
                        self.emit_asm_ast_operand(
                            &asm_ast_instruction.src,
                            &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                            &asm_ast_instruction.data_type,
                            &asm_ast_instruction.assembly_type);
                    }
                }

                // self.emit_asm_ast_operand(
                //     &asm_ast_instruction.dst,
                //     &AsmAstOperand { operand_type: AsmAstOperandType::Reg(EAX) },
                //     &asm_ast_instruction.assembly_type);

                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Cmp => {
                self.string_buffer.push_str("    cmp ");
                self.emit_asm_ast_operand(&asm_ast_instruction.src_2,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(", ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);

                // comment
                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());
                }
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Jmp => {
                self.string_buffer.push_str("    jmp");
                self.string_buffer.push_str(" ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::JmpCC => {
                self.string_buffer.push_str("    j");
                self.emit_asm_ast_operand(&asm_ast_instruction.src, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(" ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Label => {
                self.emit_asm_ast_operand(&asm_ast_instruction.src, &AsmAstOperand { operand_type: AsmAstOperandType::Unknown }, &asm_ast_instruction.data_type, &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(":");
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::SetCC => {
                self.string_buffer.push_str("    set");
                // this call will add the suffix to complete the set mnemonic
                // according to the asm_ast_instruction.src.
                // If src is ComparisonType, then ComparisonType internally stores the suffix
                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(" ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::AllocateStack => {
                match asm_ast_instruction.src.operand_type {
                    AsmAstOperandType::Imm(imm_value) => {

                        // comment
                        if asm_ast_instruction.comment.len() > 0 {
                            self.string_buffer.push_str(format!("{}", asm_ast_instruction.comment).as_str());
                        } else {
                            self.string_buffer.push_str("AsmAstMASMEmitterVisitor::AsmAstInstructionType::AllocateStack::IMM");
                        }
                        self.string_buffer.push_str("\n");

                        let i_val = imm_value as u32;

                        if i_val > 10240*2 {

                            let page_size: u32 = 0x1000;
                            let factor = i_val.div_ceil(page_size);

                            // println!("factor: {}", factor);

                            // https://stackoverflow.com/questions/15335658/is-there-any-restriction-on-the-maximum-limit-in-usage-of-stack-size

                            // usually, MSVC calls __chkstk() when a function has a large stack in
                            // order to get around the guard page issue.
                            // A similar affect to __chkstk() is achieved by touching the stack pages
                            // step-by-step until the entire stack is available.
                            // So instead of a single large sub rsp, there are several small sub rsp
                            // which cause no exeption!

                            // this loop will successively touch pages until the stack frame
                            // memory is provided. I do not understap how the stop condition
                            // of this loop works!
                            self.string_buffer.push_str("        xor eax, eax\n");
                            self.string_buffer.push_str(format!("        mov ecx, {}     ; alloc {} pages\n", factor, factor).as_str());
                            self.string_buffer.push_str("    l1:\n");
                            self.string_buffer.push_str(format!("        sub esp, {}  ; move esp one page\n", page_size).as_str());
                            self.string_buffer.push_str("        mov [esp], eax  ; touch the guard page\n");
                            self.string_buffer.push_str("        loop l1         ; keep looping\n");
                            self.string_buffer.push_str("\n");

                        } else {

                            // instruction
                            self.string_buffer.push_str(format!("    sub rsp, {}\n", imm_value).as_str()); // save space on stack for all local variables

                        }

                    }
                    _ => {

                    }
                }
            }

            AsmAstInstructionType::DeallocateStack => {
                // Nora Sandler, page 202

                match asm_ast_instruction.src.operand_type {
                    AsmAstOperandType::Imm(imm_value) => {
                        // remove stack frame
                        self.string_buffer.push_str(format!("    add rsp, {:?}  ; remove stack frame\n", imm_value).as_str());

                        // // ; epilog - restore stack pointer
                        // println!("\n    ; epilog - restore stack pointer\n");
                        // self.string_buffer.push_str("\n    ; epilog - restore stack pointer\n");
                        // println!("    mov rsp, rbp\n");
                        // self.string_buffer.push_str("    mov rsp, rbp\n");
                        // println!("    pop rbp\n");
                        // self.string_buffer.push_str("    pop rbp\n");
                    }
                    _ => {
                        todo!();
                    }
                }
            }

            AsmAstInstructionType::FunctionCall => {
                self.string_buffer.push_str(format!("    call {}\n", asm_ast_instruction.identifier).as_str());
            }

            AsmAstInstructionType::Lea => {
                // println!("{:?}", asm_ast_instruction);

                self.string_buffer.push_str("    lea ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(", ");
                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);

                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str("    ; ");
                    self.string_buffer.push_str(asm_ast_instruction.comment.clone().as_str());
                }
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::Xor => {
                // println!("[AsmAstASEmitterVisitor] {:?}", asm_ast_instruction);

                match asm_ast_instruction.assembly_type {
                    AsmAstAssemblyType::Float => {
                        self.string_buffer.push_str("    xorps ");
                    }
                    AsmAstAssemblyType::Double => {
                        self.string_buffer.push_str("    xorps ");
                    }
                    _ => {
                        self.string_buffer.push_str("    xor ");
                    }
                }

                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(", ");
                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);

                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str("    ; ");
                    self.string_buffer.push_str(asm_ast_instruction.comment.clone().as_str());
                }
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::ShiftRightArithmetic => {
                self.string_buffer.push_str("    sar ");
                self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);
                self.string_buffer.push_str(", ");
                self.emit_asm_ast_operand(&asm_ast_instruction.src,
                    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                    &asm_ast_instruction.data_type,
                    &asm_ast_instruction.assembly_type);

                if asm_ast_instruction.comment.len() > 0 {
                    self.string_buffer.push_str("    ; ");
                    self.string_buffer.push_str(asm_ast_instruction.comment.clone().as_str());
                }
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::GlobalConstantDeclaration => {
                self.string_buffer.push_str("    [AsmAstMasmEmitterVisitor] Fix GlobalConstantDeclaration ");
                self.string_buffer.push_str("\n");
            }

            AsmAstInstructionType::InlineAssembly => {
                match &asm_ast_instruction.src.operand_type {
                    AsmAstOperandType::ImmString(inline_assembly_as_string) => {
                        self.string_buffer.push_str(inline_assembly_as_string);
                        self.string_buffer.push_str("\n");
                    }
                    _ => {
                        panic!();
                    }
                }
            }

            _ => {
                panic!("{}", format!("Unhandled AsmAstInstructionType {:?}!\n", asm_ast_instruction.instruction_type).as_str());
            }
        }
    }
}


//mnemonic = "neg".to_string();
                        //self.string_buffer.push_str(format!("    {} ", mnemonic).as_str());

                        // // use dst as source
                        // self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                        //     &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                        //     // &asm_ast_instruction.assembly_type
                        //     &AsmAstAssemblyType::Byte
                        // );
                        //self.emit_asm_ast_operand(&asm_ast_instruction.dst,
                        //    &AsmAstOperand { operand_type: AsmAstOperandType::Unknown },
                        //    &AsmAstAssemblyType::Byte
                        //);

                        //match ( &asm_ast_instruction.src_data_type, &asm_ast_instruction.dst_data_type ) {
                //match &asm_ast_instruction.assembly_type {
                //    AsmAstAssemblyType::Float => {
                //        // res\C\samples\c_samples\float_3.c
                //        //self.string_buffer.push_str("    movss ");
                //        self.string_buffer.push_str("    mov ");
                //    }
                //    AsmAstAssemblyType::Double => {
                //        panic!();
                //    }
                //    _ => {
                //        self.string_buffer.push_str("    mov ");
                //    }
                //}

                //assert_ne!(asm_ast_instruction.src_data_type, DataType::DataTypeUnknown);
                //assert_ne!(asm_ast_instruction.dst_data_type, DataType::DataTypeUnknown);

                //if asm_ast_instruction.src_data_type == DataType::DataTypeFloat
                //    || asm_ast_instruction.dst_data_type == DataType::DataTypeFloat {
                //        // using mov althoug the types are float because to load
                //        // a float literal into a float variable, a hex value representation
                //        // of the IEEE 754 float is loaded into memory which is a mov operation
                //        // and not a movss operation because no SSE2 register is involved.
                //        // e.g. mov dword ptr [rbp-4], 40490FD0h
                //        self.string_buffer.push_str("    mov ");
                //} else if asm_ast_instruction.src_data_type == DataType::DataTypeDouble
                //    || asm_ast_instruction.dst_data_type == DataType::DataTypeDouble {
                //        todo!();
                //} else {
                //     self.string_buffer.push_str("    mov ");
                //}

                //match assembly_type {
                //    AsmAstAssemblyType::Float | AsmAstAssemblyType::Doubleword => {
                //        self.string_buffer.push_str(" dword ptr ");
                //    }
                //    AsmAstAssemblyType::Double | AsmAstAssemblyType::Quadword => {
                //        self.string_buffer.push_str(" qword ptr ");
                //    }
                //    _ => {
                //        panic!();
                //    }
                //}
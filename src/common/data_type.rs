use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use std::error::Error;

use crate::asm_ast::asm_ast::AsmAstAssemblyType::{self, Struct};
use crate::common::struct_decl::StructDecl;
use crate::parser::parser::LOWER_CASE_TYPES;

pub fn data_type_from_string(s: &str, ts: &HashMap<String, DataType>) -> DataType {

    if s == "int" {
        return DataType::DataTypeInt;
    } else if s == "uint" {
        return DataType::DataTypeUnsignedInt;
    } else if s == "unsigned int" {
        return DataType::DataTypeUnsignedInt;
    } else if s == "char" {
        return DataType::DataTypeChar;
    } else if s == "unsigned char" {
        return DataType::DataTypeUnsignedChar;
    } else if s == "uchar" {
        return DataType::DataTypeUnsignedChar;
    } else if s == "short" {
        return DataType::DataTypeShort;
    } else if s == "ushort" {
        return DataType::DataTypeUnsignedShort;
    } else if s == "long" {
        return DataType::DataTypeLong;
    } else if s == "ulong" {
        return DataType::DataTypeUnsignedLong;
    } else if s == "unsigned long" {
        return DataType::DataTypeUnsignedLong;
    } else if s == "float" {
        return DataType::DataTypeFloat;
    } else if s == "double" {
        return DataType::DataTypeDouble;
    } else if s == "void" {
        return DataType::DataTypeVoid;
    } else if s == "struct" {
        return DataType::DataTypeStruct(StructDecl::new());
    } else if s == "enum" {
        return DataType::DataTypeEnum(String::from("unknown"));
    } else if s == "_Bool" {
        return DataType::DataTypeBool;
    }

    if let Some(data_type) = ts.get(s) {
        return data_type.clone();
    } else {
        panic!("[DataType::FromStr] Can not parse '{}' into type", s)
    }
}

#[derive(Clone, Debug)]
pub enum DataType {
    DataTypeChar,
    DataTypeUnsignedChar,
    DataTypeInt,
    DataTypeSignedInt,
    DataTypeUnsignedInt,
    DataTypeShort,
    DataTypeSignedShort,
    DataTypeUnsignedShort,
    DataTypeLong,
    DataTypeUnsignedLong,
    DataTypeFloat,
    DataTypeDouble,
    // is it beneficial to treat void as a data type? (void-pointer?)
    DataTypeVoid,
    DataTypePointer(Box<DataType>),
    DataTypeStruct(StructDecl),
    DataTypeArray(Box<DataType>, Option<usize>),
    DataTypeTypedeffed(String),
    DataTypeEnum(String),
    DataTypeBool,
    DataTypeUnknown,
    DataTypeString,
    // first parameter - function's name
    // second parameter - data types of all the formal parameters of the function
    // third parameter - data type of the function's return value
    DataTypeFunctionDeclaration(String, Vec::<DataType>, Option<Box<DataType>>), // box to prevent recursive types which is not allowed beause of sizes
    DataTypeFunctionPointer(String)
}

// whenever println!("{}", data_type) is used then this function is called!
// If println!("{:?}", data_type) is used, this function is not called!
impl fmt::Display for DataType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DataType::DataTypeChar => write!(f, "char"),
            DataType::DataTypeUnsignedChar => write!(f, "unsigned char"),
            DataType::DataTypeInt => write!(f, "int"),
            DataType::DataTypeSignedInt => write!(f, "int"),
            DataType::DataTypeUnsignedInt => write!(f, "unsigned int"),
            DataType::DataTypeShort => write!(f, "short"),
            DataType::DataTypeSignedShort => write!(f, "short"),
            DataType::DataTypeUnsignedShort => write!(f, "unsigned short"),
            DataType::DataTypeLong => write!(f, "long"),
            DataType::DataTypeUnsignedLong => write!(f, "unsigned long"),
            DataType::DataTypeFloat => write!(f, "float"),
            DataType::DataTypeDouble => write!(f, "double"),
            DataType::DataTypeVoid => write!(f, "void"),
            DataType::DataTypeUnknown => write!(f, "unknown"),
            DataType::DataTypePointer(inner_data_type) => {
                //write!(f, "Pointer-To-[{}]", inner_data_type)
                write!(f, "{:?}", inner_data_type)
            },
            DataType::DataTypeStruct(data_type) => write!(f, "StructDecl: [{:?}]", data_type),
            DataType::DataTypeArray(data_type, size) => write!(f, "Array-Of-[{}]-Size-[{:?}]", data_type, size),
            DataType::DataTypeTypedeffed(data_type) => write!(f, "Typedeffed-[{}]", data_type),
            DataType::DataTypeEnum(enum_identifier) => write!(f, "Enum-[{}]", enum_identifier),
            DataType::DataTypeBool => write!(f, "_Bool"),
            DataType::DataTypeString => write!(f, "string"),
            DataType::DataTypeFunctionDeclaration(function_name, parameter_data_types, return_data_type)
                => write!(f, "function_name: '{}', parameter_data_types: '{:?}', return data_type: '{:?}'",
                    function_name, parameter_data_types, return_data_type),
            DataType::DataTypeFunctionPointer(function_name)
                => write!(f, "function_pointer function_name: '{}'",
                    function_name),
        }
    }
}

impl FromStr for DataType {
    type Err = Box<dyn Error>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "int" {
            Ok(DataType::DataTypeInt)
        } else if s == "uint" {
            Ok(DataType::DataTypeUnsignedInt)
        } else if s == "unsigned int" {
            Ok(DataType::DataTypeUnsignedInt)
        } else if s == "char" {
            Ok(DataType::DataTypeChar)
        } else if s == "unsigned char" {
            Ok(DataType::DataTypeUnsignedChar)
        } else if s == "uchar" {
            Ok(DataType::DataTypeUnsignedChar)
        } else if s == "short" {
            Ok(DataType::DataTypeShort)
        } else if s == "ushort" {
            Ok(DataType::DataTypeUnsignedShort)
        } else if s == "long" {
            Ok(DataType::DataTypeLong)
        } else if s == "ulong" {
            Ok(DataType::DataTypeUnsignedLong)
        } else if s == "unsigned long" {
            Ok(DataType::DataTypeUnsignedLong)
        } else if s == "float" {
            Ok(DataType::DataTypeFloat)
        } else if s == "double" {
            Ok(DataType::DataTypeDouble)
        } else if s == "void" {
            Ok(DataType::DataTypeVoid)
        } else if s == "struct" {
            Ok(DataType::DataTypeStruct(StructDecl::new()))
        } else if s == "enum" {
            Ok(DataType::DataTypeEnum(String::from("unknown")))
        } else if s == "_Bool" {
            Ok(DataType::DataTypeBool)
        } else {
            Err(format!("[DataType::FromStr] Can not parse '{}' into type", s).into())
        }
    }
}

impl PartialEq for DataType {
    fn eq(&self, other: &DataType) -> bool {

        let debug = false;
        if debug {
            println!("other: {:?}", other);
            println!("self: {:?}", self);
        }

        match (self, other) {
            (&DataType::DataTypeChar,           &DataType::DataTypeChar) => true,
            (&DataType::DataTypeUnsignedChar,   &DataType::DataTypeUnsignedChar) => true,
            (&DataType::DataTypeInt,            &DataType::DataTypeInt) => true,
            (&DataType::DataTypeSignedInt,      &DataType::DataTypeSignedInt) => true,
            (&DataType::DataTypeUnsignedInt,    &DataType::DataTypeUnsignedInt) => true,
            (&DataType::DataTypeShort,          &DataType::DataTypeShort) => true,
            (&DataType::DataTypeSignedShort,    &DataType::DataTypeSignedShort) => true,
            (&DataType::DataTypeUnsignedShort,  &DataType::DataTypeUnsignedShort) => true,
            (&DataType::DataTypeLong,           &DataType::DataTypeLong) => true,
            (&DataType::DataTypeUnsignedLong,   &DataType::DataTypeUnsignedLong) => true,
            (&DataType::DataTypeFloat,          &DataType::DataTypeFloat) => true,
            (&DataType::DataTypeDouble,         &DataType::DataTypeDouble) => true,
            (&DataType::DataTypeVoid,           &DataType::DataTypeVoid) => true,
            (&DataType::DataTypeUnknown,        &DataType::DataTypeUnknown) => true,
            (&DataType::DataTypeBool,           &DataType::DataTypeBool) => true,

            (DataType::DataTypePointer(lhs_data_type), DataType::DataTypePointer(rhs_data_type)) => {
                return lhs_data_type == rhs_data_type;
            },

            (DataType::DataTypeStruct(lhs_data_type), DataType::DataTypeStruct(rhs_data_type)) => {
                // compare the tag only
                return lhs_data_type.tag == rhs_data_type.tag;
            },

            (DataType::DataTypeArray(lhs_data_type, lhs_size), DataType::DataTypeArray(rhs_data_type, rhs_size)) => {
                return lhs_data_type == rhs_data_type;
            },

            (DataType::DataTypeTypedeffed(lhs_data_type), DataType::DataTypeTypedeffed(rhs_data_type)) => {
                todo!()
            },

            (DataType::DataTypeEnum(lhs_enum_identifier), DataType::DataTypeEnum(rhs_enum_identifier)) => {
                todo!()
            },

            (DataType::DataTypeFunctionDeclaration(lhs_function_name, lhs_parameter_types, lhs_return_data_type),
                DataType::DataTypeFunctionDeclaration(rhs_function_name, rhs_parameter_types, rhs_return_data_type)) => {
                todo!()
            },

            (DataType::DataTypeFunctionPointer(lhs_function_name), DataType::DataTypeFunctionPointer(rhs_function_name)) => {
                todo!()
            },

            _ => false,
        }
    }
}

const SIZEOF_INT: usize = 4;
const SIZEOF_ADDRESS_X64: usize = 8;

impl DataType {

    /// OLD:
    /// For arrays, the computed size is
    /// sizeof(inner element datatype) * element_count
    /// only if the element_count is specified explicitly.
    ///
    /// NEW:
    /// For arrays, the computed size is
    /// sizeof(inner element datatype)
    ///
    /// If there is no element count
    /// known, the function return the size of pointer (8 byte on x64) instead
    pub fn get_size(&self, type_system: &HashMap::<String, DataType>) -> usize
    {
        let debug = false;
        match self {
            DataType::DataTypeChar => 1,
            DataType::DataTypeUnsignedChar => 1,
            DataType::DataTypeShort => 2,
            DataType::DataTypeSignedShort => 2,
            DataType::DataTypeUnsignedShort => 2,
            DataType::DataTypeInt => SIZEOF_INT,
            DataType::DataTypeEnum(enum_identifier) => {
                // an enum is an int internally
                return SIZEOF_INT;
            }
            DataType::DataTypeBool => SIZEOF_INT,
            DataType::DataTypeUnsignedInt => 4,
            DataType::DataTypeLong => 8,
            DataType::DataTypeUnsignedLong => 8,
            DataType::DataTypeFloat => 4,
            DataType::DataTypeDouble => 8,
            DataType::DataTypePointer(inner_data_type) => {
                return SIZEOF_ADDRESS_X64; // ptr on 64 bit are 8 byte!
                // match **inner_data_type {
                //     DataType::DataTypeLong => 8,
                //     _ => {
                //         todo!();
                //     }
                // }
            }
            DataType::DataTypeTypedeffed(type_identifier) => {
                // DEBUG
                if debug {
                    println!("[DataType] type_identifier: '{}'", type_identifier);
                }
                if LOWER_CASE_TYPES {
                    if let Some(data_type) = type_system.get(&type_identifier.to_ascii_lowercase()) {
                        return data_type.get_size(type_system);
                    }
                } else {
                    if let Some(data_type) = type_system.get(&type_identifier.clone()) {
                        return data_type.get_size(type_system);
                    }
                }
                panic!("[DataType] unknown type_identifier {}", self);
            }
            DataType::DataTypeArray(data_type, size_option) => {
                if let Some(array_element_count) = size_option {
                    // println!("size: {}, data_type: {}", size, data_type);
                    let data_type_size = data_type.get_size(type_system);
                    //return data_type_size * array_element_count;
                    return data_type_size;
                } else {
                    // a formal parameter of array type has no size.
                    // In this case, assume the address of the first element.
                    // An address is 8 byte on x64, therefore return size 8.
                    //
                    // Example Code:
                    //
                    // ```
                    // int strlen(char s[])
                    // {
                    //    ...
                    // }
                    // ```
                    //panic!("size: unspecified, data_type: {}", data_type);
                    // return size of address (8 byte on x64)
                    return SIZEOF_ADDRESS_X64;
                }
            }
            DataType::DataTypeStruct(data_type) => {
                // reload the type from the type system because it
                // could have been udpdated in the type system
                let type_system_entry_option: Option<&DataType>;
                if LOWER_CASE_TYPES {
                    type_system_entry_option = type_system.get(&data_type.tag.to_lowercase());
                } else {
                    type_system_entry_option = type_system.get(&data_type.tag);
                }
                assert!(type_system_entry_option.is_some(),
                    "Could not load type system entry for: '{}'", data_type.tag);
                let dt = type_system_entry_option.unwrap().clone();
                match dt {
                    DataType::DataTypeStruct(st_decl) => {
                        return st_decl.size_in_byte;
                    }
                    _ => {
                        todo!()
                    }
                }
            }
            DataType::DataTypeString => {
                return SIZEOF_ADDRESS_X64;
            }

            // DataType::DataTypeVoid => 0,

            _ => {
                todo!("{}", self);
            }
        }
    }

    // for alignment use size()
    // Each data type is align to it's size
    pub fn get_align(&self, type_system: &HashMap::<String, DataType>) -> usize {

        // let align = self.get_size(type_system);

        // // alignment needs to be power of 2 (why: https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1447.htm
        // // > 6.2.8 Alignment of objects > "Every alignment value shall be an integral power of two.")

        // // assert power of 2
        // // https://www.includehelp.com/rust/check-a-given-number-is-the-power-of-2-using-bitwise-operator.aspx
        // assert_eq!(align & (align - 1), 0);

        let mut align = 0;

        // distinguish between elementary data type and arrays
        // the alignment of an array is the alignment of the element type
        match &self {
            DataType::DataTypeArray(element_data_type, size_option) => {

                if let Some(size) = size_option {
                    // println!("size: {}, data_type: {}", size, data_type);
                    // let data_type_size = data_type.get_size(type_system);
                    // return data_type_size * size;

                    let data_type_size = element_data_type.get_size(type_system);
                    //let temp_align = data_type_size * size;
                    align = data_type_size;
                    // if align < temp_align {
                    //     align = temp_align;
                    // }
                } else {
                    panic!("size: unspecified, data_type: {}", element_data_type);
                }
            }
            _ => {
                //let temp_align = self.get_align(type_system);
                align = self.get_size(type_system);
                // if align < temp_align {
                //     align = temp_align;
                // }
            }
        }

        align
    }
}

pub fn get_common_type(lhs_data_type: &DataType, rhs_data_type: &DataType) -> DataType {

    //// DEBUG
    //println!("[TCV] LHS-Type: {}", lhs_data_type);
    //println!("[TCV] RHS-Type: {}", rhs_data_type);

    //if matches!(lhs_data_type, DataType::DataTypeUnknown) {
    //    println!("test");
    //}
    //if matches!(rhs_data_type, DataType::DataTypeUnknown) {
    //    println!("test");
    //}

    assert_ne!(*lhs_data_type, DataType::DataTypeUnknown, "[Common] LHS: Need Type!");
    assert_ne!(*rhs_data_type, DataType::DataTypeUnknown, "[Common] RHS: Need Type!");

    // DESCRIPTION:
    //
    // Nora Sandler, page 254
    if lhs_data_type == rhs_data_type {
        return lhs_data_type.clone();
    }

    // RULE: signed + unsigned = signed

    if *lhs_data_type == DataType::DataTypeUnsignedChar && *rhs_data_type == DataType::DataTypeChar {
        return DataType::DataTypeChar;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedInt && *rhs_data_type == DataType::DataTypeChar {
        return DataType::DataTypeUnsignedInt;
    }
    if *lhs_data_type == DataType::DataTypeInt && *rhs_data_type == DataType::DataTypeUnsignedInt {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedInt && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeShort && *rhs_data_type == DataType::DataTypeChar {
        return DataType::DataTypeShort;
    }
    if *lhs_data_type == DataType::DataTypeInt && *rhs_data_type == DataType::DataTypeChar {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeShort && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeShort;
    }
    if *lhs_data_type == DataType::DataTypeShort && *rhs_data_type == DataType::DataTypeUnsignedInt {
        return DataType::DataTypeShort;
    }
    if *lhs_data_type == DataType::DataTypeInt && *rhs_data_type == DataType::DataTypeShort {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeChar && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedChar && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedChar && *rhs_data_type == DataType::DataTypeUnsignedInt {
        return DataType::DataTypeUnsignedInt;
    }
    if *lhs_data_type == DataType::DataTypeInt && *rhs_data_type == DataType::DataTypeUnsignedChar {
        return DataType::DataTypeInt;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedInt && *rhs_data_type == DataType::DataTypeShort {
        return DataType::DataTypeUnsignedInt;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedShort && *rhs_data_type == DataType::DataTypeUnsignedInt {
        return DataType::DataTypeUnsignedShort;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedShort && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeUnsignedShort;
    }
    if *lhs_data_type == DataType::DataTypeChar && *rhs_data_type == DataType::DataTypeUnsignedInt {
        return DataType::DataTypeChar;
    }
    if *lhs_data_type == DataType::DataTypeLong && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeLong;
    }
    if *lhs_data_type == DataType::DataTypeUnsignedLong && *rhs_data_type == DataType::DataTypeInt {
        return DataType::DataTypeUnsignedLong;
    }
    if *lhs_data_type == DataType::DataTypeFloat && *rhs_data_type == DataType::DataTypeDouble {
        return DataType::DataTypeFloat;
    }
    match *lhs_data_type {
        DataType::DataTypePointer(_) => {
            return (*lhs_data_type).clone();
        }
        _ => {
            //todo!();
        }
    }

    panic!("[TCV::get_common_type()] Unhandled: LHS-DataType: {} and RHS-DataType: {}",
        lhs_data_type, rhs_data_type);
}

pub fn fromAsmAstDataType(asm_ast_assembly_type: &AsmAstAssemblyType) -> DataType {

    match asm_ast_assembly_type {

        AsmAstAssemblyType::Byte => {
            DataType::DataTypeChar
        }
        AsmAstAssemblyType::Word => {
            DataType::DataTypeShort
        }
        AsmAstAssemblyType::Doubleword => {
            DataType::DataTypeInt
        }
        AsmAstAssemblyType::Quadword => {
            DataType::DataTypeLong
        }
        AsmAstAssemblyType::UnsignedByte => {
            DataType::DataTypeUnsignedChar
        }
        AsmAstAssemblyType::UnsignedWord => {
            DataType::DataTypeUnsignedShort
        }
        AsmAstAssemblyType::UnsignedDoubleword => {
            DataType::DataTypeUnsignedInt
        }
        AsmAstAssemblyType::UnsignedQuadword => {
            DataType::DataTypeUnsignedLong
        }
        AsmAstAssemblyType::Float => {
            DataType::DataTypeFloat
        }
        AsmAstAssemblyType::Double => {
            DataType::DataTypeDouble
        }
        AsmAstAssemblyType::Struct(struct_decl) => {
            DataType::DataTypeStruct(struct_decl.clone())
        }
        AsmAstAssemblyType::Unknown => {
            DataType::DataTypeUnknown
        }
    }
}

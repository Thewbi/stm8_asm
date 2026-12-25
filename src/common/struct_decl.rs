use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use crate::common::data_type::DataType::{self, DataTypeArray};

#[derive(Clone, PartialEq)]
pub struct StructDecl {
    pub(crate) tag: String,
    pub(crate) members: Vec<StructDeclMember>,
    pub(crate) size_in_byte: usize,
    debug: bool,
}

impl StructDecl {

    pub fn new() -> StructDecl {
        StructDecl {
            tag: String::new(),
            members: Vec::<StructDeclMember>::new(),
            size_in_byte: 0usize,
            debug: false,
        }
    }

    fn reload_struct_member_data_type(&self, member: &StructDeclMember, type_system: &HashMap::<String, DataType>) -> DataType {
        // reload data type from type system because it's size might have been updated

        let mut data_type_from_type_system = DataType::DataTypeUnknown;
        match &member.data_type {
            DataType::DataTypeStruct(struct_decl) => {
                data_type_from_type_system = type_system.get(&struct_decl.tag).unwrap().clone();
            }
            _ => {
                data_type_from_type_system = member.data_type.clone();
            }
        }

        return data_type_from_type_system;
    }

    // fn reload_data_type(&self, dt: &DataType, type_system: &HashMap::<String, DataType>) -> DataType {
    //     // reload data type from type system because it's size might have been updated
    //     let mut data_type_from_type_system = DataType::DataTypeUnknown;
    //     match &member.data_type {
    //         DataType::DataTypeStruct(struct_decl) => {
    //             data_type_from_type_system = type_system.get(&struct_decl.tag).unwrap().clone();
    //         }
    //         _ => {
    //             data_type_from_type_system = member.data_type.clone();
    //         }
    //     }
    //     return data_type_from_type_system;
    // }

    /// - alignment and padding rules. (Nora Sandler, page 493)
	/// - the entire struct is memory aligned with the alignment of it's most strictly
    ///   aligned member (This is the member with the largest alignment)
	///   e.g. long has an alignment of 8. If a struct contains a long,
    ///   the struct is aligned at boundaries of 8.
	/// - padding: the size of a struct must be the multiple of it's alignment.
    ///   If the struct is smaller, it is padded.
	///   e.g. long has an alignment of 8. If a struct contains a long, the struct
    ///   is aligned at boundaries of 8. If the struct has an alignment of 8,
	///   it's length must be a multiple of 8. Use padding if necessary.
    ///
    /// Debugging:
    /// https://www.embedcalc.com/structalign/#structalign
    /// https://nothingleaves.com/tools/memory-layout-visualizer/
    pub fn compute_memory_layout(&mut self,
        type_system: &HashMap::<String, DataType>,
        perform_packing: bool) -> bool
    {
        // DEBUG
        if self.debug {
            println!("compute_memory_layout() for struct_decl.tag: '{}'", self.tag);
        }

        //// DEBUG
        //if self.tag == "tagPOINT" {
        //    println!("test");
        //}
        //// DEBUG
        //if self.tag == "tagMSG" {
        //    println!("test");
        //}

        // align is the byte border at with this structure needs to be aligned
        // in memory. A struct needs to be aligned so that it satisfies the
        // largest alignment of all of it's member!
        //
        // e.g. if a struct contains a long long field, it needs to be aligned
        // to a 8-byte boundary! Because the largest field dictates the entire
        // struct's alignment
        let mut align = 0;

        let len = self.members.len();
        for i in 0..len {

            let member: &StructDeclMember = &self.members[i];

            // DEBUG
            if self.debug {
                println!("{:?}", member);
            }

            assert_ne!(member.member_name, "", "MemberField has no name!");
            assert_ne!(member.data_type, DataType::DataTypeUnknown, "Need a valid datatype!");

            let data_type_from_type_system = self.reload_struct_member_data_type(&member, type_system);

            // distinguish between elementary data type and arrays
            // the alignment of an array is the alignment of the element type
            match &data_type_from_type_system {

                DataType::DataTypeArray(element_data_type, size_option) => {
                    if let Some(size) = size_option {
                        // println!("size: {}, data_type: {}", size, data_type);
                        // let data_type_size = data_type.get_size(type_system);
                        // return data_type_size * size;

                        let data_type_size = element_data_type.get_size(type_system);
                        if data_type_size == 0 {
                            // the size of a nested struct is not available yet,
                            // it has not been computed yet!

                            // cannot compute the size if this struct! Aborting!
                            return false;
                        }

                        let temp_align = data_type_size;
                        if align < temp_align {
                            align = temp_align;
                        }
                    } else {
                        panic!("size: unspecified, data_type: {}", element_data_type);
                    }
                }

                DataType::DataTypeStruct(struct_decl_tag) => {
                    let data_type_size = data_type_from_type_system.get_size(type_system);
                    if data_type_size == 0 {
                        // the size of a nested struct is not available yet,
                        // it has not been computed yet!

                        // cannot compute the size if this struct! Aborting!
                        return false;
                    }

                    let temp_align = data_type_from_type_system.get_align(type_system);
                    if align < temp_align {
                        align = temp_align;
                    }
                }

                _ => {
                    let temp_align = data_type_from_type_system.get_align(type_system);
                    if align < temp_align {
                        align = temp_align;
                    }
                }
            }
        }

        let mut offset: usize = 0;

        let mut wasted_bytes = 0;

        let len = self.members.len();
        for i in 0..len {

            let dt = &self.members[i].data_type;
            let dt_size = DataType::get_size(&dt, type_system);
            let dt_align = DataType::get_align(&dt, type_system);

            // DEBUG
            if self.debug {

                println!("/////////////////////////////////////////////");

                println!("{:?}", &self.members[i]);

                // println!("[struct_decl.rs] data_type: {}", dt);
                // println!("[struct_decl.rs] dt_size: {}", dt_size);
                // println!("[struct_decl.rs] dt_align: {}", dt_align);
                println!("data_type: {}, dt_size: {}, dt_align: {}", dt, dt_size, dt_align);
            }

            if dt_size == 0 {
                //let dt_size = DataType::get_size(&dt, type_system);
                //println!("test");

                // cannot compute the size of a field.
                // The field might be a struct and the struct's size might
                // not have been computed yet!
                //
                // abort the computation

                // the size of a nested struct is not available yet,
                // it has not been computed yet!

                // cannot compute the size if this struct! Aborting!
                return false;
            }

            assert_ne!(dt_size, 0, "[StructDecl] Size of {} should never be zero!", dt);
            // let dt_size = DataType::get_size(&dt, type_system);
            assert_ne!(dt_align, 0, "[StructDecl] Alignment of {} should never be zero!", dt);

            // fields are aligned to a boundary!
            // This boundary is not the align of the entire struct.
            // Instead each field is aligned to a multiple of it's
            // own size!
            let old_offset = offset;
            // if the user does not want to pack the struct, insert offsets
            if !perform_packing {
                while offset % dt_align != 0 {
                    offset = offset + 1;
                }
            }
            wasted_bytes = wasted_bytes + (offset - old_offset);

            self.members[i].offset = offset;
            self.members[i].size = dt_size;
            offset = offset + dt_size;
        }

        let old_offset = offset;
        // if the user does not want to pack the struct, insert offsets
        if !perform_packing {
            while offset % align != 0 {
                offset = offset + 1;
            }
        }
        wasted_bytes = wasted_bytes + (offset - old_offset);

        // set the size into the data type
        self.size_in_byte = offset;

        let mut waste_percentage: f32 = wasted_bytes as f32 / self.size_in_byte as f32;
        waste_percentage = waste_percentage * 100.0;

        // Tools for comparison:
        //
        // 64-bit
        // https://nothingleaves.com/tools/memory-layout-visualizer/
        //
        // 32-bit
        // https://www.embedcalc.com/structalign/#structalign
        //
        //

        // DEBUG - struct layout
        if self.debug {
            println!("---------------------------------------------------");
            println!("StructDecl Tag: '{}'", self.tag);
            println!("---------------------------------------------------");
            println!("Total Size: {} bytes", self.size_in_byte);
            println!("Alignment: {}-byte", align);
            println!("Padding Waste: {} bytes ({}%)", wasted_bytes, waste_percentage);
            let len = self.members.len();
            for i in 0..len {
                let offset = &self.members[i].offset;
                let size = &self.members[i].size;
                let name = &self.members[i].member_name;
                println!("Member {}) Offset:{} Size:{} Name:{}", i, offset, size, name);
            }
        }

        // size fully computed successfully
        return true;
    }
}

impl fmt::Debug for StructDecl {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        write!(f, "struct {} {{\n", self.tag).expect("Write failed!");
        for member in &self.members {
            //write!(f, "    {} {};\n", &member.member_type, member.member_name).expect("Write failed!");
            write!(f, "    {} {}; // offset {}\n", &member.data_type, member.member_name, member.offset).expect("Write failed!");
        }
        write!(f, "}}\n").expect("Write failed!");

        Ok(())
    }
}

#[derive(Clone, PartialEq)]
pub struct StructDeclMember {
    pub(crate) member_name: String,
    pub(crate) member_type: String, // can the member_type be of type data_type.rs??? It also has to store typedefs!
    pub(crate) data_type: DataType,
    pub(crate) offset: usize,
    pub(crate) size: usize,
}

impl StructDeclMember {

    pub fn new() -> StructDeclMember {
        StructDeclMember {
            member_name: String::new(),
            member_type: String::new(),
            data_type: DataType::DataTypeUnknown,
            offset: 0usize,
            size: 0usize,
        }
    }
}

impl fmt::Debug for StructDeclMember {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        write!(f, "struct-field (StructDeclMember) {} {{\n", self.member_name).expect("Write failed!");
        write!(f, "member_name: {}\n", self.member_name).expect("Write failed!");
        write!(f, "member_type: {}\n", self.member_type).expect("Write failed!");
        write!(f, "data_type: {}\n", self.data_type).expect("Write failed!");
        write!(f, "offset: {}\n", self.offset).expect("Write failed!");
        write!(f, "size: {}\n", self.size).expect("Write failed!");
        write!(f, "}}\n").expect("Write failed!");

        Ok(())
    }
}

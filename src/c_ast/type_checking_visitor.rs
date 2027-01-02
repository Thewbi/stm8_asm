use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use std::str::FromStr;
use std::sync::atomic::Ordering;

use crate::AstNode;
use crate::AstNodeType;

use crate::SymbolTable;
use crate::asm_ast::asm_ast::AsmAstAssemblyType;
use crate::c_ast::ast_node::AstNodeOperatorType;
use crate::c_ast::ast_node::from_data_type;
use crate::c_ast::ast_node_id_counter::AST_NODE_ID_COUNTER;
use crate::common::abi::ABI;
use crate::common::data_type::DataType;
use crate::common::data_type::DataType::DataTypeChar;
use crate::common::data_type::DataType::DataTypeString;
use crate::common::data_type::DataType::DataTypeVoid;
use crate::common::data_type::data_type_from_string;
use crate::common::data_type::get_common_type;
use crate::common::struct_decl::StructDecl;
use crate::common::symbol_table::SymbolTableEntry;
use crate::common::symbol_table::SymbolTableEntryType;
use crate::parser::parser::LOWER_CASE_TYPES;

// Nora Sandler, page 178
//
// The purpose of type checking is that all declarations of identifiers and all
// usages have compatible types!
//
// Every variable identifier has a type (int, long, double, float, char, byte, ...)
// A variable can also be an array or a struct, union.
//
// Every function identifier has a return type and a fixed number of arguments
// (exception: variadic functions)
// A function cannot be declared with a function body more than once!
//
// It is not possible to call a variable like a function (function pointers???)
//

// Documentation for RefCell: https://www.youtube.com/watch?v=8O0Nt9qY_vo

// 0. parser - creates parse tree and abstract syntax tree
// 1. src\c_ast\identifier_resolution_visitor.rs - checks for duplicate or undeclared variable names
// 2. src\c_ast\type_checking_visitor.rs - performs type checking. The rules that are checked are documented in the file itself
// 3. src\tacky\tacky_visitor.rs - Generate TACKY (from AST)
// 4. asm_ast/AsmAstConversionVisitor - Converts the AST into a ASM AST for assembly with a precursory form of mnenomics
// 5. asm_ast/AsmAstFixupVisitor - replacing pseudo operands/variables with stack addresses
// 6. src\asm_ast\asm_ast_masm_emitter_visitor.rs / asm_ast/AsmAstASEmitterVisitor / ...
pub struct TypeCheckingVisitor {
    symbol_table: Rc<RefCell<SymbolTable>>,
    type_system: Rc<RefCell<HashMap::<String, DataType>>>,
    debug: bool,
}

impl TypeCheckingVisitor {

    pub fn new(
        symbol_table_param: Rc<RefCell<SymbolTable>>,
        type_system_param: Rc<RefCell<HashMap::<String, DataType>>>)
        -> TypeCheckingVisitor
    {
        TypeCheckingVisitor {
            symbol_table: symbol_table_param,
            type_system: type_system_param,
            debug: false,
        }
    }

    pub fn print_symbol_table(&self) {
        self.symbol_table.borrow().print_symbol_table();
    }

    pub fn retrieve_data_type_from_node_type(&mut self,
        ast_node: &AstNode,
        node_map: &mut Box<HashMap<usize, AstNode>>) -> DataType
    {
        match ast_node.node_type {

            AstNodeType::ConstInt => {
                return DataType::DataTypeInt;
            }

            AstNodeType::ConstUInt => {
                return DataType::DataTypeUnsignedInt;
            }

            AstNodeType::ConstLong => {
                return DataType::DataTypeLong;
            }

            AstNodeType::ConstULong => {
                return DataType::DataTypeUnsignedLong;
            }

            AstNodeType::Identifier => {
                if self.symbol_table.borrow_mut().contains(&ast_node.string_val) {
                    let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&ast_node.string_val);
                    // DEBUG
                    if self.debug {
                        println!("[TypeCheckingVisitor] {:?}", symbol_table_entry);
                    }
                    return symbol_table_entry.data_type.clone();
                } else {
                    todo!("NodeType: {:?}", ast_node.node_type);
                }
            }

            AstNodeType::Unary => {

                // Assumption: translate file pointers_5.c
                // In pointers_5.c, the unary node contains a AddrOf() subnode
                //
                //

                // RHS variable name
                let mut pointer_data_type: DataType = DataType::DataTypeUnknown;
                if let Some(right_node_id) = ast_node.rhs {
                    let right_node = node_map.get(&right_node_id).unwrap();

                    // DEBUG
                    if self.debug {
                        println!("Looking up '{}' in symbol table", right_node.string_val);
                    }

                    if !self.symbol_table.borrow_mut().contains(&right_node.string_val) {
                        panic!("Variable '{}' not contained in symbol table!", &right_node.string_val);
                    }

                    let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&right_node.string_val);

                    pointer_data_type = symbol_table_entry.data_type;
                }

                // LHS - this is the AddrOf node which shows that this is a pointer
                if let Some(left_node_id) = ast_node.lhs {
                    let left_node = node_map.get(&left_node_id).unwrap();
                    match left_node.operator_type {
                        AstNodeOperatorType::AddrOf => {
                            return DataType::DataTypePointer(Box::new(pointer_data_type));
                        }
                        AstNodeOperatorType::Dereference => {
                            return pointer_data_type;
                        }
                        _ => {
                            todo!("Unhandled: {:?}", left_node.operator_type);
                        }
                    }
                }
                todo!("Unary: {:?}", ast_node.node_type);
            }

            AstNodeType::Subscript => {
                // as a type, return the data type of the subscripted array.
                // The subscripted array is contained in the LHS

                // LHS - contains the array
                if let Some(left_node_id) = ast_node.lhs {

                    // retrieve node by id
                    let left_node = node_map.get(&left_node_id).unwrap();

                    // println!("var_name: {}", left_node.string_val);

                    // DEBUG
                    if self.debug {
                        println!("Looking up '{}' in symbol table", left_node.string_val);
                    }

                    if !self.symbol_table.borrow_mut().contains(&left_node.string_val) {
                        panic!("Variable '{}' not contained in symbol table!", &left_node.string_val);
                    }

                    let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&left_node.string_val);

                    // needs to have a type
                    assert_ne!(symbol_table_entry.data_type, DataType::DataTypeUnknown);

                    return symbol_table_entry.data_type;
                }

                panic!("Cannot determine type for node:{}", &ast_node.lhs.unwrap());
            }

            AstNodeType::Binary => {

                // as a type, return the common type of both operands
                //
                // HINT: There might have been casts inserted by this code
                // (type_checking_visitor) during the visit-calls and if you
                // check the .dot file you will not see the inserted casts
                // unless this code has run! This means during debugging, the
                // .dot file on your hard drive is stale and only contains data
                // from the last successfull run, but not from the current
                // debugging session!

                // DEBUG
                if self.debug {
                    println!("[TCV] ast_node.id: {:?}", ast_node.id);
                    println!("{:?}", ast_node);
                }

                // LHS
                let mut lhs_data_type = DataType::DataTypeUnknown;
                if let Some(left_node_id) = ast_node.lhs {

                    // DEBUG
                    if self.debug {
                        println!("[TCV] LHS:ID:{}", left_node_id);
                    }

                    // retrieve node by id
                    let left_node = node_map.get(&left_node_id).unwrap().clone();
                    match left_node.node_type {

                        AstNodeType::ConstUInt => {
                            lhs_data_type = DataType::DataTypeUnsignedInt;
                        }

                        AstNodeType::Cast => {
                            lhs_data_type = left_node.get_analyzed_data_type();
                        }

                        AstNodeType::Identifier => {
                            let lhs_symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&left_node.string_val);
                            lhs_data_type = lhs_symbol_table_entry.data_type;
                        }

                        AstNodeType::Subscript => {
                            lhs_data_type = left_node.get_analyzed_data_type();
                        }

                        AstNodeType::Binary => {
                            lhs_data_type = self.visit(left_node_id, node_map, &DataType::DataTypeUnknown);
                        }

                        _ => {
                            panic!("Unhandled type: {:?}", left_node.node_type);
                        }
                    }

                    // DEBUG
                    if self.debug {
                        println!("{:?}", left_node);
                        println!("{}", &left_node.string_val);
                    }
                }
                // ASSERT - LHS needs to have a type
                assert_ne!(lhs_data_type, DataType::DataTypeUnknown);

                // DEBUG
                // println!("[TCV][AstNodeType::Binary] LHS type: {:?}", lhs_data_type);

                // RHS
                let mut rhs_data_type = DataType::DataTypeUnknown;
                if let Some(right_node_id) = ast_node.rhs {

                    // retrieve node by id
                    let right_node = node_map.get(&right_node_id).unwrap();

                    match right_node.node_type {

                        AstNodeType::Cast => {
                            rhs_data_type = right_node.get_analyzed_data_type();
                        }

                        AstNodeType::Identifier => {
                            let rhs_symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&right_node.string_val);
                            rhs_data_type = rhs_symbol_table_entry.data_type;
                        }

                        AstNodeType::ConstInt => {
                            rhs_data_type = DataType::DataTypeInt;
                        }

                        AstNodeType::ConstUInt => {
                            rhs_data_type = DataType::DataTypeUnsignedInt;
                        }

                        _ => {
                            panic!("[TCV] Unhandled type: {:?}", right_node.node_type);
                        }
                    }
                }
                // ASSERT - RHS needs to have a type
                assert_ne!(rhs_data_type, DataType::DataTypeUnknown);
                // DEBUG
                // println!("[TCV][AstNodeType::Binary] RHS type: {:?}", rhs_data_type);

                let common_data_type = get_common_type(&lhs_data_type, &rhs_data_type);

                // DEBUG
                // println!("[TCV][AstNodeType::Binary] common_data_type: {:?}", common_data_type);

                // ast_node.analyzed_data_type = common_data_type.clone();

                common_data_type
            }

            AstNodeType::Dot | AstNodeType::Arrow => {

                // println!("-------------------------------------------------------------");
                // println!("ast_node_id: {}", ast_node.id);

                // Assumption !!!!!
                // code is: struct.struct_field
                // retrieve the type of struct_field and return
                // it as data_type

                // let mut lhs_data_type = DataType::DataTypeUnknown;

                let mut struct_variable_name = String::from("");
                let mut struct_field_name = String::from("");

                // LHS - the struct variable name
                if let Some(left_node_id) = ast_node.lhs {
                    // println!("LHS:ID:{}", left_node_id);

                    // retrieve node by id
                    let left_node = node_map.get(&left_node_id).unwrap();

                    // println!("{} {:?}", left_node.id, left_node);

                    struct_variable_name = left_node.string_val.clone();

                    // match left_node.node_type {
                    //     _ => {
                    //     }
                    // }
                }

                // LHS - the struct variable name
                if let Some(right_node_id) = ast_node.rhs {

                    // retrieve node by id
                    let left_node = node_map.get(&right_node_id).unwrap();

                    struct_field_name = left_node.string_val.clone();
                }

                // println!("struct:'{}', field:'{}'", struct_variable_name, struct_field_name);

                // println!("print_symbol_table() ------------------------------------------------------------");
                // let mut index = 0;
                // for (key, value) in self.symbol_table.borrow_mut().into_iter() {
                //     println!("{}) {} / {:?}", index, key, value);
                //     // println!("{} / {:?}", key, value.data_type);
                //     index = index + 1;
                // }
                // println!("---------------------------------------------------------------------------------");

                // DEBUG
                self.symbol_table.borrow_mut().print_symbol_table();

                // // replace original variable name with new variable name
                // let new_string_val = match self.variable_naming_source.borrow_mut().get_replaced_variable_name(&user_choosen_variable_name) {
                //     Ok(var_name) => var_name,
                //     Err(e) => {
                //         user_choosen_variable_name.clone()
                //         //panic!("{}", e);
                //     }
                // };

                // resolve variable name via the symbol table
                let struct_symbol_option = self.symbol_table.borrow_mut().get(&struct_variable_name);
                let struct_symbol = struct_symbol_option.expect(format!("No symbol for '{}' found in symbol table!\n", struct_variable_name).as_str());
                let struct_data_type: DataType = struct_symbol.data_type;

                // self.type_system.borrow_mut().get(struct_data_type.);
                match struct_data_type {

                    DataType::DataTypeStruct(struct_decl) => {
                        // println!("struct_decl");

                        // find struct member that matches the RHS of the DOT
                        let field_index_option = struct_decl.members.iter()
                            .position(|m| m.member_name == struct_field_name);
                        let field_index = field_index_option.expect("Field not found in struct!");
                        let field = struct_decl.members.get(field_index);
                        let struct_decl_member = field.unwrap();

                        return struct_decl_member.data_type.clone();
                    }

                    DataType::DataTypePointer(data_type_box) => {
                        return *data_type_box.clone();
                    }

                    _ => {
                        panic!("Unhandled DataType: {}", struct_data_type);
                    }
                }
            }

            AstNodeType::Return => {
                // DEBUG
                if self.debug {
                    println!("------------------------------------------------");
                    println!("{} {:?}", ast_node.id, ast_node);
                }

                todo!();

                // let lhs_node_id = ast_node.lhs.unwrap();

                // // let lhs_node = node_map.get(ast_node.lhs.unwrap()).unwrap();

                // return self.visit(lhs_node_id, &mut node_map, &DataType::DataTypeUnknown);
                // // return lhs_node.analyzed_data_type;
            }

            _ => {
                println!("{} {:?}", ast_node.id, ast_node);
                todo!("[TCV] NodeType: {:?}", ast_node.node_type);
            }
        }
    }

    fn program_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        let mut data_type: DataType = DataType::DataTypeUnknown;
        // visit all items in the body of the program
        for i in 0..ast_node.block_items.len() {
            let index = ast_node.block_items.len()-1-i;
            let block_item_id = ast_node.block_items[index];
            data_type = self.visit(block_item_id, node_map, expected_return_data_type);
        }
        return data_type;
    }

    fn expression_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        //// DEBUG
        //if ast_node.id == 29 {
        //    println!("[TCV::expression_handler] test");
        //}

        // DEBUG
        if self.debug {
            println!("[TCV][AstNodeType::Expression] ------------------------------------------------");
            println!("{} {:?}", ast_node.id, ast_node);
        }

        // this is inserted because lower down the code creates addrOf nodes
        // But this is the case where an existing addrOf node enters the handler.
        //
        // Because this code creates addrOf, I think the addrOf is handled elsewhere
        // therefore exit early
        if ast_node.operator_type == AstNodeOperatorType::AddrOf {
            self.visit(ast_node.rhs.unwrap(), node_map, expected_return_data_type);
            return DataType::DataTypePointer(Box::new(DataType::DataTypeChar));
        }

        assert!(ast_node.lhs.is_some());

        // LHS - data type
        let mut lhs_data_type = DataType::DataTypeUnknown;
        let mut left_node = AstNode::new(0);
        if let Some(left_node_id) = ast_node.lhs {

            //if left_node_id == 37 {
            //    println!("[TCV] test");
            //}

            // visit the left side - This might change the AST by inserting cast() nodes
            lhs_data_type = self.visit(left_node_id, node_map, expected_return_data_type);

            // retrieve AST node by id
            left_node = node_map.get(&left_node_id).unwrap().clone();

            // DEBUG
            if self.debug {
                println!("[TCV] left node: {:?}", left_node);
                println!("[TCV] lhs_data_type: {:?}", lhs_data_type);
            }
        }

        // DEBUG - output LHS type
        if self.debug {
            println!("[TCV][AstNodeType::Expression] lhs_data_type: {:?}", lhs_data_type);
        }

        // convert string into pointer to char
        if matches!(lhs_data_type, DataTypeString) {
            match expected_return_data_type {
                DataType::DataTypePointer(referenced_data_type) => {

                    if **referenced_data_type == DataType::DataTypeChar {

                        // convert the expression node into an addrOf node
                        ast_node.operator_type = AstNodeOperatorType::AddrOf;
                        ast_node.set_analyzed_data_type(DataType::DataTypePointer(Box::new(DataType::DataTypeChar)));

                        // update changed, cloned node in node_map
                        node_map.insert(ast_node.id, ast_node);

                        return DataType::DataTypeLong;
                    }
                }
                _ => {
                }
            }
        }

        // RHS - variable name or const/literal value or ADDR_OF() operator &
        let mut rhs_data_type = DataType::DataTypeUnknown;
        let mut rhs_variable_name = String::new();
        let mut right_node = AstNode::new(0);
        if let Some(right_node_id) = ast_node.rhs {

            // visit the right side - This might change the AST by inserting cast() nodes
            rhs_data_type = self.visit(right_node_id, node_map, expected_return_data_type);

            // retrieve AST node by id
            right_node = node_map.get(&right_node_id).unwrap().clone();

            // DEBUG
            if self.debug {
                println!("[TCV] right node: {:?}", right_node);
                println!("[TCV] rhs_data_type: {:?}", rhs_data_type);
            }

            // process variable name or literal and resolve it's data type
            rhs_variable_name = right_node.string_val.clone();
            match right_node.node_type {

                // Const
                //
                AstNodeType::ConstChar => {
                    return DataType::DataTypeChar;
                }
                AstNodeType::ConstUChar => {
                    return DataType::DataTypeUnsignedChar;
                }
                AstNodeType::ConstInt => {
                    return DataType::DataTypeInt;
                }
                AstNodeType::ConstUInt => {
                    return DataType::DataTypeUnsignedInt;
                }
                AstNodeType::ConstString => {
                    match lhs_data_type {
                        DataType::DataTypePointer(referenced_data_type) => {

                            // insert a AddrOf node into the AST!
                            let addrof_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                            let mut addrof_ast_node = AstNode::new(addrof_ast_node_id);
                            addrof_ast_node.node_type = AstNodeType::Expression;
                            addrof_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                            addrof_ast_node.lhs = Some(ast_node.rhs.unwrap()); // LHS is the variable or literal (value element) which needs casting
                            addrof_ast_node.set_analyzed_data_type(DataType::DataTypePointer(Box::new(DataType::DataTypeChar))); // analyzed_data_type is the type to cast into
                            addrof_ast_node.parent_id = Some(ast_node.id);
                            node_map.insert(addrof_ast_node_id, addrof_ast_node);

                            // the left node becomes child of the new middle node
                            right_node.parent_id = Some(addrof_ast_node_id);
                            node_map.insert(right_node.id, right_node);

                            // clone parent, insert new LHS, replace parent in hashmap
                            let mut ast_node_clone = ast_node.clone();
                            ast_node_clone.rhs = Some(addrof_ast_node_id);

                            // update changed, cloned node in node_map
                            node_map.insert(ast_node_clone.id, ast_node_clone);

                            // // update changed, cloned node in node_map
                            // node_map.insert(ast_node.id, ast_node);

                            return DataType::DataTypeLong;
                        }
                        _ => {

                        }
                    }
                    return DataType::DataTypeString;
                }
                AstNodeType::Conditional => {

                    let mut lhs_data_type: DataType = DataType::DataTypeUnknown;
                    let mut rhs_data_type: DataType = DataType::DataTypeUnknown;

                    if let Some(lhs_sub_node_id) = right_node.lhs {
                        let lhs_sub_node = node_map.get(&lhs_sub_node_id).unwrap().clone();
                        lhs_data_type = lhs_sub_node.get_analyzed_data_type();
                    }
                    if let Some(rhs_sub_node_id) = right_node.rhs {
                        let rhs_sub_node = node_map.get(&rhs_sub_node_id).unwrap().clone();
                        rhs_data_type = rhs_sub_node.get_analyzed_data_type();
                    }

                    // DEBUG
                    if self.debug {
                        println!("[TCV][AstNodeType::Expression] lhs_data_type: {:?}", lhs_data_type);
                        println!("[TCV][AstNodeType::Expression] rhs_data_type: {:?}", rhs_data_type);
                    }

                    let common_data_type = get_common_type(&lhs_data_type, &rhs_data_type);

                    // DEBUG
                    if self.debug {
                        println!("[TCV][AstNodeType::Expression] common_data_type: {:?}", common_data_type);
                    }

                    return common_data_type;
                }
                AstNodeType::Unary => {
                    return right_node.get_analyzed_data_type();
                }
                AstNodeType::Binary => {
                    return right_node.get_analyzed_data_type();
                }
                AstNodeType::Identifier => {
                }
                AstNodeType::Expression => {
                    return right_node.get_analyzed_data_type();
                }
                AstNodeType::Subscript => {
                    return right_node.get_analyzed_data_type();
                }

                _=> {
                    println!("[TCV] right_node.node_type: {:?}", right_node.node_type);
                    println!("[TCV] rhs_data_type: {}", rhs_data_type);
                    println!("[TCV] ASTNode: {:?}", right_node);

                    todo!("[TCV] right_node.node_type: {:?}", right_node.node_type);
                }
            }

        } else {

            // res\C\samples\c_samples\function_call_8.c
            // res\C\samples\opengl\opengl_window_0.c

            //rhs_data_type = expected_return_data_type.clone();

            return lhs_data_type;
        }

        // DEBUG
        if self.debug {
            println!("[TCV][AstNodeType::Expression] lhs_data_type: {:?}", lhs_data_type);
            println!("[TCV][AstNodeType::Expression] rhs_data_type: {:?}", rhs_data_type);
        }

        if matches!(&lhs_data_type, DataType::DataTypePointer(_))
            && matches!(&rhs_data_type, DataType::DataTypeFunctionPointer(function_name)) {

            let addr_of_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
            let mut addr_of_ast_node = AstNode::new(addr_of_ast_node_id);
            addr_of_ast_node.node_type = AstNodeType::Expression;
            addr_of_ast_node.operator_type = AstNodeOperatorType::AddrOf;

            node_map.insert(addr_of_ast_node.id, addr_of_ast_node);

            // insert AddrOf node into the AST!
            let addrof_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

            let mut addrof_ast_node = AstNode::new(addrof_ast_node_id);
            addrof_ast_node.node_type = AstNodeType::Unary;
            addrof_ast_node.operator_type = AstNodeOperatorType::AddrOf;
            addrof_ast_node.lhs = Some(addr_of_ast_node_id);
            addrof_ast_node.rhs = Some(ast_node.rhs.unwrap()); // RHS is the variable or literal (value element) which needs casting
            addrof_ast_node.operator = None;
            addrof_ast_node.set_analyzed_data_type(lhs_data_type.clone()); // analyzed_data_type is the type to cast into
            addrof_ast_node.parent_id = None;
            // TODO insert correct file and line
            addrof_ast_node.file = String::from("test.c");
            addrof_ast_node.line = 999;
            addrof_ast_node.string_val = String::from(format!("{} -> {}", rhs_data_type, expected_return_data_type));
            addrof_ast_node.src_data_type = rhs_data_type.clone();
            addrof_ast_node.dst_data_type = expected_return_data_type.clone();

            assert_ne!(addrof_ast_node.src_data_type, DataType::DataTypeUnknown);
            assert_ne!(addrof_ast_node.src_data_type, DataType::DataTypeVoid);

            assert_ne!(addrof_ast_node.dst_data_type, DataType::DataTypeUnknown);
            assert_ne!(addrof_ast_node.dst_data_type, DataType::DataTypeVoid);

            node_map.insert(addrof_ast_node_id, addrof_ast_node);

            // the right node becomes child of the new middle node
            right_node.parent_id = Some(addrof_ast_node_id);
            // update right node
            node_map.insert(right_node.id, right_node);

            // // DEBUG
            // if self.debug {
            //     println!("{}", addrof_ast_node_id);
            //     println!("{:?}", ast_node); // parent
            //     println!("{:?}", addrof_ast_node); // new middle
            //     println!("{:?}", left_node); // child
            // }

            // clone parent, insert new RHS, update parent in hashmap
            let mut ast_node_clone = ast_node.clone();
            ast_node_clone.rhs = Some(addrof_ast_node_id);
            node_map.insert(ast_node_clone.id, ast_node_clone);

        } else if ast_node.operator_type == AstNodeOperatorType::FunctionCall && ast_node.rhs.is_none() {

            // if the expression consists of a function all and the function's
            // prototype has a void return type, do not add any cast nodes

        } else if ast_node.lhs.is_some() && ast_node.rhs.is_none() {

            if matches!(lhs_data_type, DataType::DataTypePointer(_))
                && matches!(*expected_return_data_type, DataType::DataTypePointer(_))
            {
                // if both types are pointers, do not add a cast!
            }
            else if lhs_data_type != *expected_return_data_type {

                // insert a cast node into the AST!
                let cast_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

                let mut cast_ast_node = AstNode::new(cast_ast_node_id);
                cast_ast_node.node_type = AstNodeType::Cast;
                cast_ast_node.lhs = Some(ast_node.lhs.unwrap()); // LHS is the variable or literal (value element) which needs casting
                cast_ast_node.set_analyzed_data_type(lhs_data_type.clone()); // analyzed_data_type is the type to cast into
                cast_ast_node.parent_id = Some(ast_node.id);

                // TODO insert correct file and line
                cast_ast_node.file = String::from("test.c");
                cast_ast_node.line = 999;
                cast_ast_node.string_val = String::from(format!("{} -> {}", lhs_data_type, expected_return_data_type));

                cast_ast_node.src_data_type = lhs_data_type.clone();
                cast_ast_node.dst_data_type = expected_return_data_type.clone();

                assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeUnknown);
                assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeVoid);

                assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeUnknown);
                assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeVoid);

                node_map.insert(cast_ast_node_id, cast_ast_node);

                // the left node becomes child of the new middle node
                left_node.parent_id = Some(cast_ast_node_id);
                // update left node
                node_map.insert(left_node.id, left_node);

                // // DEBUG
                // if self.debug {
                //     println!("{}", cast_ast_node_id);
                //     println!("{:?}", ast_node); // parent
                //     println!("{:?}", cast_ast_node); // new middle
                //     println!("{:?}", left_node); // child
                // }

                // clone parent, insert new LHS, update parent in hashmap
                let mut ast_node_clone = ast_node.clone();
                ast_node_clone.lhs = Some(cast_ast_node_id);
                node_map.insert(ast_node_clone.id, ast_node_clone);

            }

        } else if ast_node.lhs.is_some() && ast_node.rhs.is_some() {

            // only if there are nodes on both sides

            // DEBUG
            if self.debug {
                println!("[TCV] ------------------------------------------------");
                println!("{} {:?}", ast_node.id, ast_node);
            }

            // DEBUG
            if self.debug {
                println!("[TCV] .1 lhs_type: {}, rhs_type: {}", lhs_data_type, rhs_data_type);
                println!("[TCV] .2 lhs_type: {:?}, rhs_type: {:?}", lhs_data_type, rhs_data_type);
            }

            // ASSERT
            assert_ne!(lhs_data_type, DataType::DataTypeUnknown);
            assert_ne!(rhs_data_type, DataType::DataTypeUnknown);

            // check for and insert CAST node into AST if the types differ
            //
            //

            // check if the assigned value matches the type that a pointer points to
            let mut pointer_match: bool = false;
            match &lhs_data_type {
                DataType::DataTypePointer(inner_data_type) => {

                    let dt = (*inner_data_type.as_ref()).clone();

                    match dt {
                        DataType::DataTypePointer(inner_inner_data_type) => {

                            let dt = (*inner_inner_data_type.as_ref()).clone();

                            //println!("[TCV.1] lhs_type: {}", dt);
                            //println!("[TCV.2] lhs_type: {:?}", dt);

                            pointer_match = dt == rhs_data_type;
                        }
                        _ => {

                        }
                    }

                    //println!("[TCV.1] lhs_type: {}, rhs_type: {}", **inner_data_type, rhs_data_type);
                    //println!("[TCV.2] lhs_type: {:?}, rhs_type: {:?}", **inner_data_type, rhs_data_type);

                    pointer_match = **inner_data_type == rhs_data_type;
                }
                _ => {

                }
            }

            if !pointer_match && lhs_data_type != rhs_data_type
            {
                // DEBUG
                if self.debug {
                    println!("[TCV][AstNodeType::Expression]
                    \n\n lhs_type: \n\n{:?},
                    \n\n rhs_type: \n\n{:?} \n\n", lhs_data_type, rhs_data_type);
                }

                // insert a cast node into the AST!
                let cast_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

                // DEBUG
                if self.debug {
                    println!("{}", cast_ast_node_id);
                }

                let mut cast_ast_node = AstNode::new(cast_ast_node_id);
                cast_ast_node.node_type = AstNodeType::Cast;
                cast_ast_node.lhs = Some(ast_node.rhs.unwrap()); // LHS is the variable or literal (value element) which needs casting
                cast_ast_node.set_analyzed_data_type(lhs_data_type.clone()); // analyzed_data_type is the type to cast into
                cast_ast_node.parent_id = Some(ast_node.id);

                cast_ast_node.src_data_type = lhs_data_type.clone();
                cast_ast_node.dst_data_type = rhs_data_type.clone();

                assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeUnknown);
                assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeUnknown);

                node_map.insert(cast_ast_node_id, cast_ast_node);

                // the left node becomes child of the new middle node
                right_node.parent_id = Some(cast_ast_node_id);
                node_map.insert(right_node.id, right_node);

                // // DEBUG
                // if self.debug {
                //     println!("{}", cast_ast_node_id);
                //     println!("{:?}", ast_node); // parent
                //     println!("{:?}", cast_ast_node); // new middle
                //     println!("{:?}", left_node); // child
                // }

                // clone parent, insert new LHS, replace parent in hashmap
                let mut ast_node_clone = ast_node.clone();
                ast_node_clone.rhs = Some(cast_ast_node_id);
                node_map.insert(ast_node_clone.id, ast_node_clone);
            }

            //
            // if there is a right-hand side (RHS), then process it
            //

            // for variable declarations including initializers where
            // the value for initialization is a function-call, the
            // RHS node is empty! So check if the RHS node is present.
            //
            // e.g. int i = add_func(1, 2);
            if let Some(right_node_id) = ast_node.rhs {

                let symbol_table_entry_lhs_option
                    = self.symbol_table.borrow_mut().get(&rhs_variable_name);

                let symbol_table_entry_lhs
                    = symbol_table_entry_lhs_option.expect(
                        format!("[TCV] No symbol for '{}' found in symbol table!\n", rhs_variable_name).as_str());

                // DEBUG
                if self.debug {
                    println!("[TCV] symbol_table_entry_lhs: {:?}", symbol_table_entry_lhs);
                }

                // Nora Sandler, page 399
                //
                // if the RHS of the assignment is an Array, then the type checker has to insert
                // a new AddrOf node into the AST!
                //
                // The AddrOf node has to have the type "Pointer to Array-Element-Type"
                // and the purpose of this node is to implicitly convert an array to a pointer to the first
                // element of said array, when the array is used in a pointer assignment like so:
                //
                // array_4.c
                // "int *my_pointer = my_array;"

                //
                // insert ADDR OF operator
                //

                if symbol_table_entry_lhs.is_array {

                    let insert_node: bool = false;
                    if insert_node {

                        // insert a AddrOf node into the AST!
                        let addrof_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                        let mut addrof_ast_node = AstNode::new(addrof_ast_node_id);
                        addrof_ast_node.node_type = AstNodeType::Expression;
                        addrof_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                        addrof_ast_node.lhs = Some(ast_node.lhs.unwrap()); // LHS is the variable or literal (value element) which needs casting
                        addrof_ast_node.set_analyzed_data_type(DataType::DataTypePointer(Box::new(symbol_table_entry_lhs.data_type))); // analyzed_data_type is the type to cast into
                        addrof_ast_node.parent_id = Some(ast_node.id);
                        node_map.insert(addrof_ast_node_id, addrof_ast_node);

                        // the left node becomes child of the new middle node
                        left_node.parent_id = Some(addrof_ast_node_id);
                        node_map.insert(left_node.id, left_node);

                        // clone parent, insert new LHS, replace parent in hashmap
                        let mut ast_node_clone = ast_node.clone();
                        ast_node_clone.lhs = Some(addrof_ast_node_id);

                        // update changed, cloned node in node_map
                        node_map.insert(ast_node_clone.id, ast_node_clone);

                    } else {

                        // convert the expression node into an addrOf node

                        ast_node.operator_type = AstNodeOperatorType::AddrOf;
                        ast_node.set_analyzed_data_type(DataType::DataTypePointer(Box::new(symbol_table_entry_lhs.data_type)));

                        // update changed, cloned node in node_map
                        node_map.insert(ast_node.id, ast_node);
                    }
                }
            }
        }

        return lhs_data_type;
    }

    fn identifier_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        if self.debug {
            println!("[TCV] {:?}", ast_node);
        }

        //self.symbol_table.borrow_mut().print_symbol_table();

        // first check if the symbol exists in the symbol table
        if !self.symbol_table.borrow_mut().contains(&ast_node.string_val) {
            println!("[TCV] {:?}", ast_node);
            panic!("[TCV] Variable '{}' not contained inside the symbol table!", &ast_node.string_val);
        }

        // retrieve the symbol entry for the symbol
        let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&ast_node.string_val);

        //// DEBUG
        //if ast_node.string_val == "userdef_var.0" {
        //    if symbol_table_entry.data_type == DataType::DataTypeChar {
        //        panic!();
        //    }
        //}

        let mut analyzed_data_type: DataType = DataType::DataTypeUnknown;

        match symbol_table_entry.symbol_table_entry_type {

            SymbolTableEntryType::Function => {
                analyzed_data_type = DataType::DataTypeFunctionPointer(ast_node.string_val.clone());
            }

            _ => {
                // ASSERT - a type is required
                assert_ne!(symbol_table_entry.data_type, DataType::DataTypeUnknown,
                    "symbol_table_entry: {:?} has DataTypeUnknown! Need valid data type!",
                    symbol_table_entry);

                analyzed_data_type = symbol_table_entry.data_type.clone();
            }
        }

        // update the node
        ast_node.set_analyzed_data_type(analyzed_data_type.clone());

        // the cloned node has been changed.
        // Replace the original node in the node_map to preserve the change
        node_map.insert(ast_node.id, ast_node);

        return analyzed_data_type.clone();
    }

    fn while_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // LHS - expression_ast_node, condition, e.g. a < 10
        if let Some(expression_node_id) = ast_node.lhs {
            self.visit(expression_node_id, node_map, expected_return_data_type);
        }

        // RHS - statement
        if let Some(statement_node_id) = ast_node.rhs {
            self.visit(statement_node_id, node_map, expected_return_data_type);
        }

        return DataType::DataTypeUnknown;
    }

    fn do_while_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // LHS
        if let Some(expression_node_id) = ast_node.lhs {
            self.visit(expression_node_id, node_map, expected_return_data_type);
        }

        // RHS
        if let Some(statement_node_id) = ast_node.rhs {
            self.visit(statement_node_id, node_map, expected_return_data_type);
        }

        // expression - expression_ast_node, condition, e.g. a < 10
        if let Some(expression_node_id) = ast_node.expression {
            self.visit(expression_node_id, node_map, expected_return_data_type);
        }

        // BLOCK_ITEMS - instructions and declarations
        for i in 0..ast_node.block_items.len() {
            let idx = ast_node.block_items.len()-1-i;
            let block_item_id = ast_node.block_items[idx];
            self.visit(block_item_id, node_map, expected_return_data_type);
        }

        return DataType::DataTypeUnknown;
    }

    fn for_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // LHS - initialization, e.g.: a = 0
        if let Some(left_node_id) = ast_node.lhs {
            self.visit(left_node_id, node_map, expected_return_data_type);
        }

        // expression - expression_ast_node, condition, e.g. a < 10
        if let Some(expression_node_id) = ast_node.expression {
            self.visit(expression_node_id, node_map, expected_return_data_type);
        }

        // RHS - post, e.g.: a = a + 1
        if let Some(right_node_id) = ast_node.rhs {
            self.visit(right_node_id, node_map, expected_return_data_type);
        }

        // BLOCK_ITEMS - instructions and declarations
        for i in 0..ast_node.block_items.len() {
            let idx = ast_node.block_items.len()-1-i;
            let block_item_id = ast_node.block_items[idx];
            self.visit(block_item_id, node_map, expected_return_data_type);
        }

        return DataType::DataTypeUnknown;
    }

    fn switch_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        //
        // expression
        //

        if let Some(expression_id) = ast_node.expression {
            self.visit(expression_id, node_map, expected_return_data_type);
        }

        //
        // Body Statement - block_items (cases and a default statement)
        //

        // BLOCK_ITEMS - instructions and declarations
        for i in 0..ast_node.block_items.len() {
            let idx = ast_node.block_items.len()-1-i;
            let block_item_id = ast_node.block_items[idx];
            self.visit(block_item_id, node_map, expected_return_data_type);
        }

        return DataType::DataTypeUnknown;
    }

    fn arrow_dot_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        if self.debug {
            println!("[TCV][AstNodeType::Arrow | AstNodeType::Dot] -----------------------------------------------------------");
            println!("{} {:?}", ast_node.id, ast_node);
        }

        // let node = node_map.get(&ast_node.id).unwrap();

        // LHS - base object (ptr or struct)
        let lhs_node_id = ast_node.lhs.unwrap();
        // DEBUG
        // println!("[TCV] lhs_node_id: {}", &lhs_node_id);
        let lhs_node = node_map.get(&lhs_node_id).unwrap();
        let base_object_name = lhs_node.string_val.clone();
        // DEBUG
        // println!("{:?}", lhs_node);

        // RHS - retrieve the accessed field that is contained inside the base object
        let rhs_node_id = ast_node.rhs.unwrap();
        // DEBUG
        // println!("[TCV] rhs_node_id: {}", &rhs_node_id);
        let rhs_node = node_map.get(&rhs_node_id).unwrap();
        let field_name = rhs_node.string_val.clone();
        // DEBUG
        // println!("[TCV] rhs_node_id: {}, field_name: '{}'", &rhs_node_id, field_name);
        // DEBUG
        // println!("lhs_node: {:?}", lhs_node);

        //
        // resolve base variable name to symbol
        //

        // let lhs_symbol = self.symbol_table.borrow_mut().retrieve(&lhs_node.string_val);
        // // DEBUG
        // // println!("[TCV] lhs_symbol: \n\n{:?}", lhs_symbol);
        // // retrieve data type of base variable / lhs_symbol
        // let lhs_data_type = lhs_symbol.data_type;
        // // DEBUG
        // // println!("[TCV] lhs_data_type: \n\n {}", &lhs_data_type);

        let lhs_data_type = self.visit(lhs_node_id, node_map, expected_return_data_type);

        //
        // this final step determines the type which is ultimately returned as the
        // data type for this DOT or ARROW AST node for further type checking
        //

        // return data type of the field which is accessed within base object

        match lhs_data_type {
            DataType::DataTypePointer(dest_data_type) => {
                // DEBUG
                // println!("dest_data_type: {}", &dest_data_type);
                match *dest_data_type {
                    DataType::DataTypeStruct(struct_decl_val) => {
                        // DEBUG
                        // println!("struct_decl: {:?}", struct_decl_val);
                        // println!("struct_decl_val.tag: '{:?}'", struct_decl_val.tag);
                        // println!("field_name: '{:?}'", field_name);
                        let temp_ts = self.type_system.borrow_mut();
                        let entry = temp_ts.get(&struct_decl_val.tag).unwrap();
                        // println!("entry: '{:?}'", entry);
                        match entry {
                            DataType::DataTypeStruct(struct_decl) => {
                                // let struct_decl = struct_decl_val;
                                let struct_decl_member = struct_decl.members.iter().find(|f| f.member_name == field_name);
                                return struct_decl_member.unwrap().data_type.clone();
                            }
                            _ => {
                                panic!();
                            }
                        }
                    }
                    _ => {
                        panic!("Unhandled ptr destination data type: {:?}", dest_data_type);
                    }
                }
            }
            DataType::DataTypeStruct(struct_decl_val) => {
                // DEBUG
                // println!("struct_decl: {:?}", struct_decl_val);
                let struct_decl = struct_decl_val;
                let struct_decl_member = struct_decl.members.iter().find(|f| f.member_name == field_name);
                let return_data_type = struct_decl_member.unwrap().data_type.clone();
                // DEBUG
                if self.debug {
                    println!("[TCV] For base-object: '{}', field-Name: '{}' returning data type: {:?}",
                        base_object_name, field_name, return_data_type);
                }
                return return_data_type;
            }
            _ => {
                panic!("Unhandled data type: {:?}", lhs_data_type);
            }
        }
    }

    fn subscript_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        // println!("{}", ast_node.id);

        let mut lhs_data_type: DataType = DataType::DataTypeUnknown;
        let mut rhs_data_type: DataType = DataType::DataTypeUnknown;

        // LHS contains the type
        if let Some(left_node_id) = ast_node.lhs {

            let visit_data_type
                = self.visit(left_node_id, node_map, expected_return_data_type);

            // DEBUG
            if self.debug {
                println!("[TCV-0.1] visit_data_type: {}", visit_data_type);
                println!("[TCV-0.2] visit_data_type: {:?}", visit_data_type);
            }

            match visit_data_type {
                DataType::DataTypeArray(inner_data_type, array_element_count) => {
                    lhs_data_type = *inner_data_type.clone();
                    //println!("[TCV-1.1] {}", lhs_data_type.clone());
                    //println!("[TCV-1.2] {:?}", lhs_data_type.clone());
                }
                _ => {
                    lhs_data_type = visit_data_type;
                    //println!("[TCV-2.1] {}", lhs_data_type.clone());
                    //println!("[TCV-2.2] {:?}", lhs_data_type.clone());
                }
            }
        }

        // RHS contains the type
        if let Some(right_node_id) = ast_node.rhs {

            let visit_data_type
                = self.visit(right_node_id, node_map, expected_return_data_type);

            // DEBUG
            if self.debug {
                println!("[TCV] visit_data_type: {:?}", visit_data_type);
            }

            let right_node = node_map.get(&right_node_id).unwrap().clone();
            rhs_data_type = self.retrieve_data_type_from_node_type(&right_node, node_map);
        }

        // DEBUG
        if self.debug {
            println!("[TCV-3.1] {}", lhs_data_type.clone());
            println!("[TCV-3.2] {:?}", lhs_data_type.clone());
        }

        ast_node.set_analyzed_data_type(lhs_data_type.clone());

        // update changed node
        node_map.insert(ast_node.id, ast_node);

        return lhs_data_type;
    }

    fn function_declaration_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // Structure:
        // RHS - return type
        // string_val - function name
        // parameters - the parameters
        // LHS - is a block which contains all instructions in it's block_items field

        let mut temp_function_name = String::new();
        let mut temp_parameter_count = 0;

        let mut new_symbol_table_entry = SymbolTableEntry::new();

        new_symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Function;

        // function name
        //
        //
        {
            // println!("[TCV] {:?}", ast_node);

            if let Some(function_name_id) = ast_node.function_name_ast_node {

                let function_name_node = node_map.get(&function_name_id).unwrap();

                // println!("[TCV] {:?}", function_name_node);

                // declaration needs a function name
                assert!(function_name_node.string_val.len() > 0);

                temp_function_name = function_name_node.string_val.clone();

                // println!("[TCV] temp_function_name: {}", temp_function_name);

                new_symbol_table_entry.name = temp_function_name.clone();
                new_symbol_table_entry.initial_name = temp_function_name.clone();

                // set the ABI away from default system V to windows ABI based on the name!
                // This is trash! The correct way is to parse the prototype from the
                // windows.h header and look for the WINAPI keyword and then treat the
                // function as windows ABI.
                match temp_function_name.as_str() {
                    // "GetModuleHandleW" |
                    // "RegisterClassExW" |
                    // "UnregisterClassW" |
                    // "DefWindowProcW" |
                    // "CreateFileA" |
                    // "CreateWindowExW" |
                    // "DestroyWindow" |
                    // "GetMessageW" |
                    // "PeekMessageW" |
                    // "DispatchMessageW" |
                    // "ShowWindow" |
                    // "TranslateMessage" |
                    // "PostQuitMessage" |
                    // "GetDC" |
                    // "ReleaseDC" |
                    // "ChoosePixelFormat" |
                    // "SetPixelFormat" |
                    // "wglCreateContext" |
                    // "wglMakeCurrent" |
                    // "glClearColor" |
                    // "glClearDepth" |
                    // "glLoadIdentity" |
                    // "glEnable" |
                    // "glDepthFunc" |
                    // "glHint" |
                    // "glShadeModel" |
                    // "glClear" |
                    // "SwapBuffers"

                    "CreateFileA" |
                    "OpenFile" |
                    "WriteFile" |
                    "ReadFile" |

                    "ExitProcess" |

                    "GetModuleHandleW" |
                    "LoadCursorW" |
                    "LoadIconW" |
                    "RegisterClassExW" |
                    "rn RegisterClassW" |
                    "UnregisterClassW" |
                    "rn CreateWindowEx" |
                    "CreateWindowExW" |
                    "DestroyWindow" |
                    "ShowWindow" |
                    "UpdateWindow" |
                    "DefWindowProcW" |
                    "PostQuitMessage" |
                    "GetMessageW" |
                    "PeekMessageW" |
                    "TranslateMessage" |
                    "DispatchMessageW" |
                    "GetLastError" |
                    "GetDC" |
                    "ReleaseDC" |

                    "ChoosePixelFormat" |
                    "SetPixelFormat" |
                    "SwapBuffers" |

                    "wglCreateContext" |
                    "wglMakeCurrent" |

                    "glViewport" |
                    "glMatrixMode" |
                    "glLoadIdentity" |
                    "glShadeModel" |
                    "glClearColor" |
                    "glClearDepth" |
                    "glClear" |
                    "glEnable" |
                    "glDepthFunc" |
                    "glHint" |
                    "glLineWidth" |
                    "glVertex2f" |
                    "glBegin" |
                    "glEnd" |
                    "glTranslatef" |
                    "glGenTextures" |
                    "glBindTexture" |
                    "glTexImage2D" |
                    "glColor3f" |
                    "glTexCoord2f" |
                    "glDisable" |
                    "glFlush" |
                    "glTexParameteri" |

                    "gluPerspective" |
                    "gluLookAt" |

                    "glewInit" |

                    //"glGenFramebuffers" |
                    //"glBindFramebuffers" |
                    //"glFramebufferTexture2D" |
                    //"glCheckFramebufferStatus"

                    "__glewGenFramebuffersEXT" |
                    "__glewBindFramebuffersEXT" |
                    "__glewFramebufferTexture2DEXT" |
                    "__glewCheckFramebufferStatusEXT"

                    => {
                        new_symbol_table_entry.abi = ABI::WINAPI;
                    }
                    _ => {
                        // reminder to not forget
                        if temp_function_name.ends_with("Ex") {
                            panic!("{} - Maybe add the function into the WINAPI list above!", temp_function_name);
                        }
                        if temp_function_name.ends_with("A") {
                            panic!("{} - Maybe add the function into the WINAPI list above!", temp_function_name);
                        }
                        if temp_function_name.ends_with("ExA") {
                            panic!("{} - Maybe add the function into the WINAPI list above!", temp_function_name);
                        }
                        if temp_function_name.ends_with("W") {
                            panic!("{} - Maybe add the function into the WINAPI list above!", temp_function_name);
                        }
                        if temp_function_name.ends_with("ExW") {
                            panic!("{} - Maybe add the function into the WINAPI list above!", temp_function_name);
                        }

                    }
                }
            }
        }

        // parameters
        //
        //
        {
            temp_parameter_count = ast_node.parameters.len();
            for i in 0..ast_node.parameters.len() {
                let parameter_ast_node_id = ast_node.parameters[i];

                let ast_node = node_map.get(&parameter_ast_node_id);

                // DEBUG
                if self.debug {
                    println!("[TCV] parameter_ast_node: ast_node:{:?}", ast_node);
                }

                let parameter_data_type
                    = self.visit(parameter_ast_node_id, node_map, expected_return_data_type);

                // DEBUG
                if self.debug {
                    println!("[TCV] parameter_data_type: {:?}", parameter_data_type);
                    println!("[TCV::function_declaration_handler] parameter_data_type: {:?}", parameter_data_type);
                }

                // ASSERT: need a type!
                assert_ne!(parameter_data_type, DataType::DataTypeUnknown);

                new_symbol_table_entry.parameter_data_types.push(parameter_data_type);
            }
        }

        // RHS - Return type
        //
        //
        let mut return_type: DataType = DataType::DataTypeUnknown;
        let mut temp_data_type_as_string = String::new();
        let mut data_type_as_enum = DataType::DataTypeUnknown;
        if let Some(right_node_id) = ast_node.rhs {

            let right_node = node_map.get(&right_node_id).unwrap();

            // DEBUG
            if self.debug {
                println!("{:?}", right_node);
            }

            match right_node.node_type {
                AstNodeType::DataType => {
                    // OK
                }
                AstNodeType::TypeSpecifier(_) => {
                    // OK
                }
                AstNodeType::Pointer => {
                    // OK
                }
                AstNodeType::StructureDeclaration => {
                    // OK
                }
                _ => {
                    todo!("Need a type! Handle: '{:?}'", right_node.node_type);
                }
            }

            temp_data_type_as_string = right_node.string_val.clone();

            // determine the data type that is assigned to this AST node
            // data_type_as_enum = match DataType::from_str(&temp_data_type_as_string) {
            //     Ok(data_type_result) => data_type_result,
            //     Err(e) => panic!("should be valid DataType: {e}"),
            // };

            {
                let ts = self.type_system.borrow_mut();
                data_type_as_enum = ts.get(&temp_data_type_as_string).unwrap().clone();
            }

            // println!("data_type_as_enum: '{}'", data_type_as_enum);

            return_type = self.visit(right_node_id, node_map, &data_type_as_enum);
        }

        {
            // LHS - body of function == block with statements as block_items
            if let Some(left_node_id) = ast_node.lhs {
                self.visit(left_node_id, node_map, &data_type_as_enum);

                new_symbol_table_entry.has_body = true;
            }
        }

        //new_symbol_table_entry.data_type = data_type_as_enum;
        new_symbol_table_entry.data_type = return_type.clone();
        new_symbol_table_entry.parameter_count = temp_parameter_count;

        // if the function has already been inserted into the symbol table,
        // check if the next declaration matches (in return data type and
        // parameter amount)

        if self.symbol_table.borrow_mut().contains(&temp_function_name) {

            // DEBUG
            if self.debug {
                println!("[TCV] Function name already contained in symbol_table: '{}'",
                    temp_function_name);
                println!("[TCV] new symbol_table has body?: '{}'",
                    new_symbol_table_entry.has_body);
            }

            let existing_symbol_table_entry
                = self.symbol_table.borrow_mut().retrieve(&temp_function_name);

            // compare prototypes
            if new_symbol_table_entry != existing_symbol_table_entry {
                panic!("[ERR] Invalid function declaration for '{}'!
                    Does not match earlier declaration (return type and/or parameter count)!",
                    temp_function_name);
            }

            // check for a second implementation with body
            if new_symbol_table_entry.has_body && existing_symbol_table_entry.has_body {
                panic!("[ERR] Two different function declarations for '{}'
                    both having a body found!
                    Only one body per declaration is allowed!",
                    temp_function_name)
            }

            // update the existing entry because now the new entry might have a body
            if new_symbol_table_entry.has_body {

                // DEBUG
                if self.debug {
                    println!("[TCV] Updating symbol_table entry for function: '{}'",
                        temp_function_name);
                }

                // update identifier and respective entry into symbol table
                assert_ne!(new_symbol_table_entry.data_type, DataType::DataTypeUnknown);
                self.symbol_table.borrow_mut().insert(temp_function_name.clone(), new_symbol_table_entry);
            }

        } else {

            // DEBUG
            if self.debug {
                println!("[TCV] Inserting function into symbol_table: '{}'.
                    Does the inserted entry have a function body?: '{}'",
                    temp_function_name,
                    new_symbol_table_entry.has_body
                );
            }

            // ASSERT
            assert_ne!(new_symbol_table_entry.data_type, DataType::DataTypeUnknown);

            // add identifier and respective entry into symbol table
            self.symbol_table.borrow_mut().insert(temp_function_name.clone(), new_symbol_table_entry);
        }

        return return_type;
    }

    fn block_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        let mut data_type: DataType = DataType::DataTypeUnknown;
        for i in 0..ast_node.block_items.len() {
            // DEBUG
            if self.debug {
                println!("BlockItem {}:", i+1);
            }
            let index = ast_node.block_items.len()-1-i;
            let block_item_id = ast_node.block_items[index];
            data_type = self.visit(block_item_id, node_map, expected_return_data_type);
        }
        return data_type;
    }

    fn block_item_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // LHS
        if let Some(left_node_id) = ast_node.lhs {
            return self.visit(left_node_id, node_map, expected_return_data_type);
        }
        todo!();
    }

    fn conditional_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        // expression - the expression
        // LHS - TRUE statement
        // RHS - FALSE statement

        let ast_node = node_map.get(&ast_node_id).unwrap().clone();

        let lhs_ast_node_id = ast_node.lhs.unwrap();
        let lhs_data_type: DataType = self.visit(lhs_ast_node_id, node_map, expected_return_data_type);

        let rhs_ast_node_id = ast_node.rhs.unwrap();
        let rhs_data_type: DataType = self.visit(rhs_ast_node_id, node_map, expected_return_data_type);

        let common_data_type = get_common_type(&lhs_data_type, &rhs_data_type);

        return common_data_type;
    }

    fn binary_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        if self.debug {
            println!("[TCV] {} {:?}", ast_node.id, ast_node);
        }

        // DEBUG
        // if ast_node.id == 28 {
        //     println!("Test");
        // }

        let mut lhs_type = DataType::DataTypeUnknown;
        let mut rhs_type = DataType::DataTypeUnknown;

        // LHS
        let mut left_node_id_retrieved = 0;
        if let Some(left_node_id) = ast_node.lhs {

            left_node_id_retrieved = left_node_id;

            // DEBUG
            if self.debug {
                println!("[TCV] left_node_id: {}", left_node_id);
            }

            let analyzed_type
                = self.visit(left_node_id, node_map, expected_return_data_type);

            // DEBUG
            if self.debug {
                println!("[TCV] LHS: analyzed_type: {:?}", analyzed_type);
            }

            let mut left_node = node_map.get(&left_node_id).unwrap().clone();
            let left_node_symbol_name = left_node.string_val.clone();
            left_node.set_analyzed_data_type(analyzed_type.clone());
            node_map.insert(left_node.id, left_node);
            // println!("LHS: left_node.get_analyzed_data_type(): {:?}", left_node.get_analyzed_data_type());
            // println!("LHS: id:{} {:?}", left_node_id, left_node);

            lhs_type = analyzed_type.clone();

            // check if a function name is used where a variable name should be used (e.g. b = foo + a)
            if self.symbol_table.borrow_mut().contains(&left_node_symbol_name) {

                let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&left_node_symbol_name);

                // DEBUG
                if self.debug {
                    println!("[TypeCheckingVisitor] {:?}", symbol_table_entry);
                }

                match symbol_table_entry.symbol_table_entry_type {
                    SymbolTableEntryType::Function => {
                        panic!("Function name used as a variable in an expression!");
                    }
                    _ => {

                    }
                }

                // retrieve LHS data type from symbol table
                lhs_type = symbol_table_entry.data_type;
            }
        }

        // RHS
        let mut right_node_id_retrieved = 0;
        if let Some(right_node_id) = ast_node.rhs {

            right_node_id_retrieved = right_node_id;

            // DEBUG
            if self.debug {
                println!("[TCV] right_node_id: {}", right_node_id);
            }

            let analyzed_type = self.visit(right_node_id.clone(), node_map, expected_return_data_type);

            // DEBUG
            if self.debug {
                println!("[TCV] RHS: analyzed_type: {:?}", analyzed_type);
            }

            let mut right_node = node_map.get(&right_node_id).unwrap().clone();
            let right_node_symbol_name = right_node.string_val.clone();
            right_node.set_analyzed_data_type(analyzed_type.clone());
            node_map.insert(right_node.id, right_node);
            // println!("LHS: right_node.get_analyzed_data_type(): {:?}", right_node.get_analyzed_data_type());

            // println!("RHS: id:{} {:?}", right_node_id, right_node);

            //rhs_type = self.retrieve_data_type_from_node_type(right_node, node_map);
            rhs_type = analyzed_type.clone();

            // check if a function name is used where a variable name should be used (e.g. b = a + foo)
            if self.symbol_table.borrow_mut().contains(&right_node_symbol_name) {

                let symbol_table_entry =
                    self.symbol_table.borrow_mut().retrieve(&right_node_symbol_name);

                // DEBUG
                if self.debug {
                    println!("[TypeCheckingVisitor] {:?}", symbol_table_entry);
                }

                match symbol_table_entry.symbol_table_entry_type {
                    SymbolTableEntryType::Function => {
                        panic!("Function name used as a variable in an expression!");
                    }
                    _ => {

                    }
                }
            }
        }

        // DEBUG
        if self.debug {
            println!("[TCV] Node_ID: {}, LHS-Type: {}", left_node_id_retrieved, lhs_type);
            println!("[TCV] Node_ID: {}, RHS-Type: {}", right_node_id_retrieved, rhs_type);
        }

        let common_data_type;

        match ast_node.operator_type {

            // Nora Sandler, page 255. Binary Logical-AND/OR has type int (1 == true, 0 == false)
            AstNodeOperatorType::LogicalAnd | AstNodeOperatorType::LogicalOr => {
                ast_node.set_analyzed_data_type(DataType::DataTypeInt);
                common_data_type = DataType::DataTypeInt;
            }

            _ => {

                common_data_type = get_common_type(&lhs_type, &rhs_type);

                // DEBUG
                if self.debug {
                    println!("[TCV] common_data_type: {}", common_data_type);
                }

                ast_node.set_analyzed_data_type(common_data_type.clone());

                let ast_node_parent_id = ast_node.id;

                // LHS cast
                //
                // if the types differ, insert a cast in order to align
                // the type of the LHS with the common type
                if let Some(left_node_id) = ast_node.lhs {

                    let mut left_node = node_map.get(&left_node_id).unwrap().clone();

                    // DEBUG
                    if self.debug {
                        println!("[TCV] left_node.analyzed_data_type: {}",
                            left_node.get_analyzed_data_type());
                    }

                    // ASSERT the node needs a type!
                    assert_ne!(left_node.get_analyzed_data_type(),
                        DataType::DataTypeUnknown,
                            "Node-Id: {}, Node has no analyzed_data_type!",
                            left_node.id);

                    if left_node.get_analyzed_data_type() != common_data_type
                    {
                        //
                        // insert a cast node into the AST!
                        //

                        // retrieve id
                        let cast_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

                        // DEBUG
                        if self.debug {
                            println!("{}", cast_ast_node_id);
                        }

                        // build ASTNode
                        let mut cast_ast_node = AstNode::new(cast_ast_node_id);
                        cast_ast_node.node_type = AstNodeType::Cast;
                        cast_ast_node.lhs = Some(left_node.id); // LHS is the variable or literal (value element) which needs casting
                        cast_ast_node.set_analyzed_data_type(common_data_type.clone()); // analyzed_data_type is the type to cast into
                        cast_ast_node.parent_id = Some(ast_node.id);
                        // TODO insert correct file and line
                        cast_ast_node.file = String::from("test.c");
                        cast_ast_node.line = 999;
                        cast_ast_node.string_val = String::from(format!("{} -> {}", lhs_type, rhs_type));
                        //cast_ast_node.string_val = String::from(format!("{} -> {}", left_node.get_analyzed_data_type(), common_data_type));

                        cast_ast_node.src_data_type = lhs_type.clone();
                        cast_ast_node.dst_data_type = rhs_type.clone();

                        //cast_ast_node.src_data_type = left_node.get_analyzed_data_type();
                        //cast_ast_node.dst_data_type = common_data_type.clone();

                        assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeUnknown);
                        assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeVoid);
                        assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeUnknown);
                        assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeVoid);

                        // add to ASTNode map
                        node_map.insert(cast_ast_node_id, cast_ast_node);

                        // the left node becomes child of the new middle node
                        left_node.parent_id = Some(cast_ast_node_id);

                        // update left node
                        node_map.insert(left_node.id, left_node);

                        // // DEBUG
                        // if self.debug {
                        //     println!("{}", cast_ast_node_id);
                        //     println!("{:?}", ast_node); // parent
                        //     println!("{:?}", cast_ast_node); // new middle
                        //     println!("{:?}", left_node); // child
                        // }

                        // clone parent, insert new LHS, replace parent in hashmap
                        let mut ast_node_clone = ast_node.clone();
                        ast_node_clone.lhs = Some(cast_ast_node_id);

                        node_map.insert(ast_node_clone.id, ast_node_clone);

                        // the cloned node has been changed.
                        // Replace the original node in the node_map to preserve the change
                        //node_map.insert(ast_node.id, ast_node);
                    }
                }

                // RHS cast
                //
                // if the types differ, insert a cast in order to align
                // the type of the RHS with the common type
                if let Some(right_node_id) = ast_node.rhs {

                    let mut right_node = node_map.get(&right_node_id).unwrap().clone();

                    // the node needs a type!
                    assert_ne!(right_node.get_analyzed_data_type(),
                        DataType::DataTypeUnknown,
                        "Node-Id: {}, Node has no analyzed_data_type!",
                        right_node.id);

                    if right_node.get_analyzed_data_type() != common_data_type {

                        // retrieve id
                        let cast_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                        // build ASTNode
                        let mut cast_ast_node = AstNode::new(cast_ast_node_id);
                        cast_ast_node.node_type = AstNodeType::Cast;
                        cast_ast_node.lhs = Some(right_node.id); // LHS is the variable or literal (value element) which needs casting
                        cast_ast_node.set_analyzed_data_type(common_data_type.clone()); // analyzed_data_type is the type to cast into
                        cast_ast_node.parent_id = Some(ast_node_parent_id);
                        cast_ast_node.string_val = String::from(format!("{} -> {}", right_node.get_analyzed_data_type(), common_data_type));

                        cast_ast_node.src_data_type = right_node.get_analyzed_data_type();
                        cast_ast_node.dst_data_type = common_data_type.clone();

                        assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeUnknown);
                        assert_ne!(cast_ast_node.src_data_type, DataType::DataTypeVoid);
                        assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeUnknown);
                        assert_ne!(cast_ast_node.dst_data_type, DataType::DataTypeVoid);

                        // TODO insert correct file and line
                        cast_ast_node.file = String::from("test.c");
                        cast_ast_node.line = 999;

                        // add to ASTNode map
                        node_map.insert(cast_ast_node_id, cast_ast_node);

                        // the left node becomes child of the new middle node
                        right_node.parent_id = Some(cast_ast_node_id);

                        // update right node
                        node_map.insert(right_node.id, right_node);

                        // // DEBUG
                        // if self.debug {
                        //     println!("{}", cast_ast_node_id);
                        //     println!("{:?}", ast_node); // parent
                        //     println!("{:?}", cast_ast_node); // new middle
                        //     println!("{:?}", left_node); // child
                        // }

                        // clone parent, insert new RHS
                        let mut ast_node_clone = ast_node.clone();
                        ast_node_clone.rhs = Some(cast_ast_node_id);

                        // update/replace parent in hashmap
                        node_map.insert(ast_node_clone.id, ast_node_clone);

                        // // the cloned node has been changed.
                        // // Replace the original node in the node_map to preserve the change
                        // node_map.insert(ast_node.id, ast_node);
                    }
                }
            }
        }

        // set the new common data type into the node of the binary computation
        let temp_node = node_map.get(&ast_node_id).unwrap().clone();
        let mut ast_node_clone = temp_node.clone();
        ast_node_clone.set_analyzed_data_type(common_data_type.clone());

        // update changed node
        node_map.insert(ast_node_clone.id, ast_node_clone);

        return common_data_type.clone();
    }

    fn function_call_handler(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        if self.debug {
            println!("[TCV::FunctionCall] ast_node.id: {}, ast_node: {:?}", ast_node.id, ast_node);
        }

        let function_name = ast_node.string_val.clone();

        // DEBUG
        if self.debug {
            println!("[TCV::FunctionCall] function-identifier: '{:?}'", function_name);
        }

        // make sure, the identifier is a function name/call
        // and not a variable. Also check argument count
        if self.symbol_table.borrow_mut().contains(&function_name) {

            let existing_symbol_table_entry
                = self.symbol_table.borrow_mut().retrieve(&function_name);

            if existing_symbol_table_entry.symbol_table_entry_type
                == SymbolTableEntryType::Variable {

                panic!("[ERR] Symbol {} is not a function but a variable!
                    Cannot call variable!", &function_name);

            } else {

                // DEBUG
                if self.debug {
                    // DEBUG
                    println!("[TCV] [OK] Symbol {} is a declared function! Checking arguments next!", &function_name);
                    println!("existing_symbol_table_entry: {:?}", existing_symbol_table_entry);
                    // PARAMETERS / ARGUMENTS
                    for i in 0..ast_node.parameters.len() {
                        let parameter_ast_node_id = &ast_node.parameters[ast_node.parameters.len()-1-i];
                        println!("ARGUMENT_{}: ast_node_id: {:?}", i, parameter_ast_node_id);
                    }
                }

                // argument count must match
                if ast_node.parameters.len() != existing_symbol_table_entry.parameter_count {
                    // check the case where the function has void parameter type and
                    // no actual parameter has been specified during the function call
                    // e.g. test_function();
                    if ast_node.parameters.len() == 0 && existing_symbol_table_entry.parameter_count == 1 {
                        if existing_symbol_table_entry.parameter_data_types[0] == DataTypeVoid {
                            // it is allowed to specify no actual parameters if the one and
                            // only parameter is of type void
                        } else {
                            panic!("[ERR] Symbol {} is called with incorrect amount of arguments!
                                Arguments expected: {}. Found: {}.",
                                &function_name,
                                existing_symbol_table_entry.parameter_count,
                                ast_node.parameters.len());
                        }
                    } else {
                        panic!("[ERR] Symbol {} is called with incorrect amount of arguments!
                            Arguments expected: {}. Found: {}.",
                            &function_name,
                            existing_symbol_table_entry.parameter_count,
                            ast_node.parameters.len());
                    }
                } else {
                    // DEBUG
                    if self.debug {
                        println!("[OK] Arguments to {} match! Arguments expected: {}. Found: {}.",
                            &function_name, existing_symbol_table_entry.parameter_count,
                            ast_node.parameters.len());
                    }

                    // DEBUG
                    if self.debug {
                        println!("[TCV] existing_symbol_table_entry: {:?}",
                            existing_symbol_table_entry);
                    }

                    // type check each individual argument.
                    //
                    // the type of the actual argument has to match
                    // or be convertible to the formal parameter's data type!

                    // DEBUG
                    if self.debug {
                        println!("[TCV] ast_node: {:?}", ast_node);
                    }

                    // DEBUG
                    if self.debug {
                        println!("[TypeCheckingVisitor] Parameters: {:?}", ast_node.parameters);
                    }

                    // DEBUG
                    if self.debug {
                        println!("[TCV] ast_node: {:?}", ast_node);
                    }

                    let param_count = ast_node.parameters.len();

                    // PARAMETERS / ARGUMENTS
                    for i in 0..param_count {

                        // DEBUG
                        if self.debug {
                            println!("[TCV] parameter #: {}", i);
                        }

                        // actual parameter
                        //
                        //
                        let actual_parameter_ast_node_id = &ast_node.parameters[param_count-1-i];
                        let mut actual_parameter_ast_node = node_map.get(actual_parameter_ast_node_id).unwrap().clone();

                        // DEBUG - output actual parameter AST node
                        if self.debug {
                            println!("[TCV] actual_parameter_ast_node: {:?}", actual_parameter_ast_node);
                            //println!("[TCV] ActualParameter: actual_parameter_datatype: {:?}", actual_parameter_ast_node.node_type);
                            //println!("[TCV] ActualParameter: ARGUMENT {}): node_id: {:?}, ast_node: {:?}",
                            //    i, actual_parameter_ast_node_id, actual_parameter_ast_node);
                        }

                        // determine data type of actual parameter
                        let mut actual_parameter_datatype = DataType::DataTypeUnknown;
                        match actual_parameter_ast_node.node_type {
                            AstNodeType::ConstChar => {
                                actual_parameter_datatype = DataType::DataTypeChar;
                            }
                            AstNodeType::ConstUChar => {
                                actual_parameter_datatype = DataType::DataTypeUnsignedChar;
                            }
                            AstNodeType::ConstInt => {
                                actual_parameter_datatype = DataType::DataTypeInt;
                            }
                            AstNodeType::ConstLong => {
                                actual_parameter_datatype = DataType::DataTypeLong;
                            }
                            AstNodeType::ConstUInt => {
                                actual_parameter_datatype = DataType::DataTypeInt;
                            }
                            AstNodeType::ConstULong => {
                                actual_parameter_datatype = DataType::DataTypeUnsignedLong;
                            }
                            AstNodeType::ConstDouble => {
                                actual_parameter_datatype = DataType::DataTypeDouble;
                            }
                            AstNodeType::ConstString => {
                                actual_parameter_datatype = DataType::DataTypeString;
                            }
                            AstNodeType::Unary => {
                                // DEBUG
                                if self.debug {
                                    println!("[TCV] unary ast_node: {:?}", actual_parameter_ast_node);
                                }
                                match actual_parameter_ast_node.operator_type {
                                    AstNodeOperatorType::AddrOf => {
                                        actual_parameter_datatype = DataType::DataTypeUnsignedLong;
                                    }
                                    _ => {

                                    }
                                }
                            }
                            AstNodeType::Binary => {

                                let lhs_id = actual_parameter_ast_node.lhs.expect("Need LHS id!");
                                let rhs_id = actual_parameter_ast_node.lhs.expect("Need RHS id!");

                                let lhs_data_type = self.visit(lhs_id, node_map, expected_return_data_type);
                                let rhs_data_type = self.visit(lhs_id, node_map, expected_return_data_type);

                                // DEBUG
                                if self.debug {
                                    println!("[TCV] actual_parameter_ast_node: {:?}", actual_parameter_ast_node);
                                    println!("[TCV] lhs_data_type: {:?}, rhs_data_type: {:?}", lhs_data_type, rhs_data_type);
                                }

                                match actual_parameter_ast_node.operator_type {
                                    AstNodeOperatorType::Or => {
                                        let common_data_type = get_common_type(&lhs_data_type, &rhs_data_type);
                                        actual_parameter_datatype = common_data_type.clone();

                                        actual_parameter_ast_node.analyzed_data_type = common_data_type.clone();

                                        //actual_parameter_ast_node.node_type = from_data_type(&actual_parameter_datatype);
                                        // actual_parameter_ast_node.node_type = type_from_data_type(&actual_parameter_datatype);
                                        actual_parameter_ast_node.node_type = AstNodeType::Expression;

                                        node_map.insert(actual_parameter_ast_node.id, actual_parameter_ast_node);
                                    }
                                    _ => {
                                        todo!();
                                    }
                                }

                                assert_ne!(actual_parameter_datatype, DataType::DataTypeUnknown, "[TCV] Need data type!");
                            }
                            AstNodeType::Dot => {
                                actual_parameter_datatype = self.visit(actual_parameter_ast_node.id, node_map, expected_return_data_type)
                            }
                            _ => {
                                let string_val = actual_parameter_ast_node.string_val.clone();

                                // DEBUG
                                if self.debug {
                                    println!("[TCV] Other. NodeType: '{:?}', string_val: '{}'",
                                        actual_parameter_ast_node.node_type,
                                        string_val);
                                }

                                let symbol_tbl = self.symbol_table.borrow_mut();
                                if !symbol_tbl.contains_key(&string_val) {
                                    panic!("[TCV] Symbol Table does not contain the key: '{:?}'. ast_node: {:?}", string_val, actual_parameter_ast_node);
                                }
                                let symbol_table_entry = symbol_tbl.retrieve(&string_val);
                                actual_parameter_datatype = symbol_table_entry.data_type;

                                assert_ne!(actual_parameter_datatype, DataType::DataTypeUnknown, "[TCV] Need data type!");
                            }
                        }

                        // DEBUG
                        if self.debug {
                            println!("[TCV] actual_parameter_datatype: {}", actual_parameter_datatype);
                        }

                        // ASSERT that a data type is found
                        assert_ne!(actual_parameter_datatype, DataType::DataTypeUnknown,
                            "Need data type!");

                        // formal parameter - identify formal parameter data type
                        //
                        //
                        let formal_parameter_datatype =
                            existing_symbol_table_entry.parameter_data_types[i].clone();

                        // DEBUG
                        if self.debug {
                            println!("[TCV] formal_parameter_datatype: {}",
                                formal_parameter_datatype);
                        }

                        // ASSERT that a data type is found
                        assert_ne!(formal_parameter_datatype, DataType::DataTypeUnknown,
                            "Need data type!");

                        // ignore non-consequential type differences and make
                        // types the same implicitly!
                        //

                        // cast int -> long
                        if actual_parameter_datatype == DataType::DataTypeInt {
                            if formal_parameter_datatype == DataType::DataTypeLong {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast char -> unsigned char
                        if actual_parameter_datatype == DataType::DataTypeChar {
                            if formal_parameter_datatype == DataType::DataTypeUnsignedChar {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast unsigned char -> int
                        if actual_parameter_datatype == DataType::DataTypeUnsignedChar {
                            if formal_parameter_datatype == DataType::DataTypeInt {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast (signed) char -> int
                        if actual_parameter_datatype == DataType::DataTypeChar {
                            if formal_parameter_datatype == DataType::DataTypeInt {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast int -> long
                        if actual_parameter_datatype == DataType::DataTypeInt {
                            if formal_parameter_datatype == DataType::DataTypeLong {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast int -> unsigned long
                        if actual_parameter_datatype == DataType::DataTypeInt {
                            if formal_parameter_datatype == DataType::DataTypeUnsignedLong {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // cast int -> unsigned int
                        if actual_parameter_datatype == DataType::DataTypeInt {
                            if formal_parameter_datatype == DataType::DataTypeUnsignedInt {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        if actual_parameter_datatype == DataType::DataTypeFloat {
                            if formal_parameter_datatype == DataType::DataTypeDouble {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }
                        if actual_parameter_datatype == DataType::DataTypeDouble {
                            if formal_parameter_datatype == DataType::DataTypeFloat {
                                actual_parameter_datatype = formal_parameter_datatype.clone();
                            }
                        }

                        // DEBUG
                        if self.debug {
                            println!("[TCV] ActualParameter: actual_parameter_datatype: {:?}",
                                actual_parameter_datatype);
                            println!("[TCV] FormalParameter: formal_parameter_datatype: {:?}",
                                formal_parameter_datatype);
                        }

                        let mut both_are_pointers: bool = false;
                        if matches!(actual_parameter_datatype, DataType::DataTypePointer(_))
                            && matches!(formal_parameter_datatype, DataType::DataTypePointer(_)) {
                            both_are_pointers = true;
                        }

                        match actual_parameter_datatype {
                            DataType::DataTypeTypedeffed(actual_parameter_inner_type) => {
                                let mut result_type: DataType = DataType::DataTypeUnknown;
                                {
                                    let ts = self.type_system.borrow_mut();
                                    result_type = ts.get(&actual_parameter_inner_type).unwrap().clone();
                                }
                                actual_parameter_datatype = result_type;
                            }
                            _ => {

                            }
                        }

                        // add cast or addrOf-operator
                        if !both_are_pointers && actual_parameter_datatype != formal_parameter_datatype {

                            // check if formal_parameter_datatype is a pointer
                            match formal_parameter_datatype {

                                DataType::DataTypePointer(formal_inner_data_type) => {

                                    // DEBUG
                                    if self.debug {
                                        println!("[TCV] formal_inner_data_type: {:?}", *formal_inner_data_type);
                                        println!("[TCV] actual_parameter_datatype: {:?}", actual_parameter_datatype);
                                    }

                                    let mut is_character_object = false;
                                    let mut is_array = false;
                                    match actual_parameter_datatype {
                                        DataType::DataTypeString => {
                                            is_character_object = true;
                                        }
                                        DataType::DataTypeArray(inner_type, array_element_count) => {
                                            if *inner_type == DataType::DataTypeChar || *inner_type == DataType::DataTypeUnsignedChar {
                                                is_character_object = true;
                                            }
                                            is_array = true;
                                        }
                                        _ => {

                                        }
                                    }

                                    match (*formal_inner_data_type, is_character_object) {

                                        ( DataType::DataTypeUnsignedChar | DataType::DataTypeChar, true ) => {

                                            // if the formal parameter is pointer-to-[char]
                                            // and the actual parameter is a string-literal, then
                                            // insert a new AddrOf() node to convert the string-literal
                                            // constant into it's address so that the types match!
                                            //
                                            // The goal is to compile calls like these:
                                            // where a string literal or char array is automatically
                                            // converted into the address to the first character
                                            //
                                            // function_1("test");
                                            //
                                            // or
                                            //
                                            // char buffer[100];
                                            // ReadFile(file_handle,
                                            //    buffer,
                                            //    100,
                                            //    0,
                                            //    0
                                            // );

                                            let addr_of_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let mut addr_of_ast_node = AstNode::new(addr_of_ast_node_id);
                                            addr_of_ast_node.node_type = AstNodeType::Expression;
                                            addr_of_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                                            addr_of_ast_node.string_val = String::from("msg_const_val");
                                            addr_of_ast_node.string_val.push_str("_");
                                            addr_of_ast_node.string_val.push_str(&addr_of_ast_node_id.to_string());

                                            {
                                                // SYMBOL_TABLE_CONST_STRING
                                                //
                                                let string_val = ast_node.string_val.clone();

                                                // insert param into the symbol table
                                                let mut symbol_table_entry: SymbolTableEntry = SymbolTableEntry::new();
                                                symbol_table_entry.name = addr_of_ast_node.string_val.clone();
                                                symbol_table_entry.initial_name = addr_of_ast_node.string_val.clone();
                                                symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Variable;
                                                symbol_table_entry.data_type = DataType::DataTypeString;
                                                symbol_table_entry.parameter_count = 0usize;
                                                symbol_table_entry.has_body = false;
                                                symbol_table_entry.is_array = false;
                                                symbol_table_entry.is_pointer = false;
                                                symbol_table_entry.string_val = string_val.clone();
                                                let mut symbol_tbl = self.symbol_table.borrow_mut();

                                                symbol_tbl.insert(addr_of_ast_node.string_val.clone(), symbol_table_entry);
                                            }

                                            addr_of_ast_node.lhs = Some(*actual_parameter_ast_node_id);
                                            addr_of_ast_node.rhs = Some(*actual_parameter_ast_node_id);
                                            node_map.insert(addr_of_ast_node.id, addr_of_ast_node);

                                            self.visit(addr_of_ast_node_id, node_map, expected_return_data_type);

                                            // replace parameter
                                            ast_node.parameters[param_count-1-i] = addr_of_ast_node_id;

                                         }
                                         _ => {
                                            if is_array {

                                                // formal parameter is pointer and actual parameter is an array

                                                // In C it is valid to put an array identifier into a formal parameter
                                                // of type pointer because an array is auto-converted into it's address.
                                                //
                                                // In order to convert an array into it's address, an AddrOf node is
                                                // inserted which is then converted into a LEA (load effective address)
                                                // instruction for retrieving the address of the array

                                                let addr_of_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut addr_of_ast_node = AstNode::new(addr_of_ast_node_id);
                                                addr_of_ast_node.node_type = AstNodeType::Expression;
                                                addr_of_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                                                addr_of_ast_node.string_val = String::from("msg_const_val");
                                                addr_of_ast_node.string_val.push_str("_");
                                                addr_of_ast_node.string_val.push_str(&addr_of_ast_node_id.to_string());
                                                addr_of_ast_node.lhs = Some(*actual_parameter_ast_node_id);
                                                addr_of_ast_node.rhs = Some(*actual_parameter_ast_node_id);
                                                node_map.insert(addr_of_ast_node.id, addr_of_ast_node);

                                                self.visit(addr_of_ast_node_id, node_map, expected_return_data_type);

                                                // replace parameter
                                                ast_node.parameters[param_count-1-i] = addr_of_ast_node_id;
                                            }
                                         }
                                     }
                                }

                                DataType::DataTypeTypedeffed(formal_inner_data_type) => {
                                    let mut result_type: DataType = DataType::DataTypeUnknown;
                                    {
                                        let ts = self.type_system.borrow_mut();
                                        result_type = ts.get(&formal_inner_data_type).unwrap().clone();
                                    }
                                    if result_type != actual_parameter_datatype {
                                        panic!();
                                    }
                                }

                                _ => {
                                    println!("");
                                    println!("[TCV] parameter#: {}", i);
                                    println!("[TCV] actual_parameter_datatype: {}", actual_parameter_datatype);
                                    println!("[TCV] formal_parameter_datatype: {}", formal_parameter_datatype);

                                    panic!();
                                }
                            }
                        }
                    }
                }

                node_map.insert(ast_node.id, ast_node);

                return existing_symbol_table_entry.data_type;
            }

        } else {
            panic!("[ERR] Symbol '{}' is not contained in the symbol table! Cannot call undefined symbol!", &function_name);
        }
    }

    pub fn visit(&mut self,
        ast_node_id: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        expected_return_data_type: &DataType) -> DataType
    {
        // DEBUG
        if self.debug {
            println!("[TCV][visit] ast_node_id: {}", ast_node_id);
        }

        let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();

        // DEBUG
        if self.debug {
            println!("[TCV][visit] ast_node: {:?}", &ast_node);
        }

        match ast_node.node_type {

            AstNodeType::Program => {
                return self.program_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::ConstInt => {
                return DataType::DataTypeInt;
            }

            AstNodeType::ConstLong => {
                return DataType::DataTypeLong;
            }

            AstNodeType::ConstUInt => {
                return DataType::DataTypeUnsignedInt;
            }

            AstNodeType::ConstULong => {
                return DataType::DataTypeUnsignedLong;
            }

            AstNodeType::ConstDouble => {
                return DataType::DataTypeDouble;
            }

            AstNodeType::ConstChar => {
                return DataType::DataTypeChar;
            }

            AstNodeType::ConstUChar => {
                return DataType::DataTypeUnsignedChar;
            }

            AstNodeType::ConstString => {
                return DataType::DataTypeString;
            }

            AstNodeType::Structure => {

                // DEBUG
                if self.debug {
                    println!("[TCV] struct ast_node: {:?}", ast_node);
                }

                let struct_data_type: DataType;

                if LOWER_CASE_TYPES {
                    struct_data_type = self.type_system.borrow_mut().get(&ast_node.string_val.to_lowercase()).unwrap().clone();
                } else {
                    struct_data_type = self.type_system.borrow_mut().get(&ast_node.string_val).unwrap().clone();
                }

                match struct_data_type {
                    DataType::DataTypeStruct(struct_decl) => {
                        return DataType::DataTypeStruct(struct_decl.clone());
                    }
                    _ => {
                        panic!();
                    }
                }
            }

            AstNodeType::Array => {

                let mut inner_data_type: DataType = DataType::DataTypeUnknown;

                {
                    let data_type_name = ast_node.string_val;
                    let ts = self.type_system.borrow();
                    inner_data_type = data_type_from_string(&data_type_name, &ts);
                }

                // let mut inner_data_type: DataType = DataType::from_str(&data_type_name).unwrap();

                let mut array_element_count_option: Option<usize> = None;
                // array element count
                if let Some(left_node_id) = ast_node.lhs {

                    let lhs_result = self.visit(left_node_id, node_map, &DataType::DataTypeUnknown);

                    // DEBUG
                    if self.debug {
                        println!("lhs_result: {:?}", lhs_result);
                    }

                    let lhs_ast_node = node_map.get(&left_node_id).unwrap();

                    // DEBUG
                    if self.debug {
                        println!("[TCV] lhs_ast_node: {:?}", lhs_ast_node);
                    }

                    match i32::from_str_radix(&lhs_ast_node.string_val, 10) {
                        Ok(parsed_i32_value) => {
                            let value_as_i32: i32 = i32::from_str_radix(&lhs_ast_node.string_val, 10).expect("REASON");
                            let value_as_usize: usize = value_as_i32 as usize;
                            array_element_count_option = Some(value_as_usize);
                        }
                        Err(error_message) => {

                        }
                    }
                }

                let node_data_type_id_option = ast_node.data_type;
                if let Some(node_data_type_id) = node_data_type_id_option {
                    // println!("node_data_type_id: '{}'", node_data_type_id);
                    let node_data_type_ast_node = node_map.get(&node_data_type_id).unwrap();
                    // println!("node_data_type_ast_node: {:?}", node_data_type_ast_node);

                    inner_data_type = node_data_type_ast_node.get_analyzed_data_type();
                }

                return DataType::DataTypeArray(Box::new(inner_data_type), array_element_count_option)
            }

            AstNodeType::Expression => {
                return self.expression_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Identifier => {
                return self.identifier_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Return => {

                // DEBUG
                if self.debug {
                    println!("[TCV] -------------------------------------------------------------");
                    println!("[TCV] id: {} ast_node: {:?}", ast_node.id, ast_node);
                }

                // find the function which is terminated when this return executes

                // let mut data_type: DataType = DataType::DataTypeUnknown;

                // LHS
                if let Some(left_node_id) = ast_node.lhs {

                    let data_type = self.visit(left_node_id, node_map, expected_return_data_type);

                    // println!("{}", data_type);

                    ast_node.set_analyzed_data_type(data_type.clone());

                    // the cloned node has been changed.
                    // Replace the original node in the node_map to preserve the change
                    node_map.insert(ast_node.id, ast_node);

                    // let left_node = node_map.get(&left_node_id).unwrap();
                    // match left_node.node_type {

                    //     AstNodeType::ConstInt |
                    //     AstNodeType::ConstLong |
                    //     AstNodeType::ConstUInt |
                    //     AstNodeType::ConstULong |
                    //     AstNodeType::ConstDouble => {
                    //         // DEBUG
                    //         if self.debug {
                    //             print!("Constant");
                    //             print!(" {:?}", left_node.string_val);
                    //             println!(" [{:?}]", left_node.analyzed_data_type);
                    //         }

                    //         // DEBUG
                    //         if self.debug {
                    //             println!("id: {}", ast_node.id);
                    //         }

                    //         ast_node.analyzed_data_type = DataType::DataTypeInt;

                    //         if expected_return_data_type != &ast_node.analyzed_data_type {
                    //             panic!("Return type of function does not match data type of the return statement!");
                    //         }

                    //         data_type = self.retrieve_data_type_from_node_type(&ast_node, node_map);

                    //         // the cloned node has been changed. Replace the original node in the node_map to preserve the change
                    //         node_map.insert(ast_node.id, ast_node);
                    //     }

                    //     AstNodeType::Identifier => {
                    //         if !self.symbol_table.borrow_mut().contains(&left_node.string_val) {
                    //             panic!("Variable '{}' not contained!", &left_node.string_val);
                    //         }
                    //         let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&left_node.string_val);
                    //         ast_node.analyzed_data_type = symbol_table_entry.data_type;

                    //         if expected_return_data_type != &ast_node.analyzed_data_type {
                    //             panic!("Return type of function does not match data type of the return statement!");
                    //         }

                    //         // the cloned node has been changed. Replace the original node in the node_map to preserve the change
                    //         node_map.insert(ast_node.id, ast_node);
                    //     }

                    //     _ => {
                    //         panic!("Unexpected node type!");
                    //     }
                    // }

                    return data_type;

                } else {

                    let data_type = DataType::DataTypeInt;

                    ast_node.set_analyzed_data_type(data_type.clone());

                    // the cloned node has been changed.
                    // Replace the original node in the node_map to preserve the change
                    node_map.insert(ast_node.id, ast_node);

                    return data_type;
                }
            }

            AstNodeType::If => {
                // Expression
                if let Some(expression_node_id) = ast_node.expression {
                    self.visit(expression_node_id, node_map, expected_return_data_type);
                }

                // LHS
                if let Some(left_node_id) = ast_node.lhs {
                    self.visit(left_node_id, node_map, expected_return_data_type);
                }

                // RHS
                if let Some(right_node_id) = ast_node.rhs {
                    self.visit(right_node_id, node_map, expected_return_data_type);
                }

                return DataType::DataTypeUnknown;
            }

            AstNodeType::Unary => {
                // DEBUG
                if self.debug {
                    println!("[TCV] ------------------------------------------------");
                    println!("{} {:?}", ast_node.id, ast_node);
                }

                let mut data_type: DataType = DataType::DataTypeUnknown;

                let lhs_option = ast_node.lhs;
                let rhs_option = ast_node.rhs;
                let operator_option = ast_node.operator;

                let mut rhs_data_type = DataType::DataTypeUnknown;

                // RHS - src parameter of the unary operator
                if let Some(right_node_id) = rhs_option {

                    rhs_data_type = self.visit(right_node_id, node_map, expected_return_data_type);

                    // println!("[TCV::Unary] rhs_data_type: {}", rhs_data_type);

                    let right_node = node_map.get(&right_node_id).unwrap();

                    // Nora Sandler, page 254.
                    // Not is always creating integer values 1 (= true), (0 = false)
                    match ast_node.operator_type {

                        AstNodeOperatorType::Complement | AstNodeOperatorType::Not => {
                            let analyzed_data_type = rhs_data_type.clone();
                            ast_node.set_analyzed_data_type(analyzed_data_type.clone());
                            data_type = analyzed_data_type.clone();

                            // the cloned node has been changed. It now has a type
                            // Replace the original node in the node_map to preserve the change
                            node_map.insert(ast_node.id, ast_node);
                        }

                        AstNodeOperatorType::Dot | AstNodeOperatorType::Arrow => {
                            let analyzed_data_type = self.retrieve_data_type_from_node_type(&ast_node, node_map);
                            ast_node.set_analyzed_data_type(analyzed_data_type.clone());
                            data_type = analyzed_data_type.clone();

                            // the cloned node has been changed. It now has a type
                            // Replace the original node in the node_map to preserve the change
                            node_map.insert(ast_node.id, ast_node);
                        }

                        AstNodeOperatorType::AddrOf => {
                            // the result of the AddrOf() operation is an address.
                            // An address/pointer is 64-bit in size on x64 systems
                            ast_node.set_analyzed_data_type(DataType::DataTypeUnsignedLong);
                            data_type = DataType::DataTypeUnsignedLong;

                            // the cloned node has been changed. It now has a type
                            // Replace the original node in the node_map to preserve the change
                            node_map.insert(ast_node.id, ast_node);
                        }

                        _ => {
                            if !self.symbol_table.borrow_mut().contains(&right_node.string_val) {
                                panic!("ast_node.operator_type: {:?}, right-node-id: {}, Variable '{}' not contained!",
                                    ast_node.operator_type, right_node.id, &right_node.string_val);
                            }
                            let symbol_table_entry = self.symbol_table.borrow_mut().retrieve(&right_node.string_val);
                            ast_node.set_analyzed_data_type(symbol_table_entry.data_type.clone());

                            data_type = symbol_table_entry.data_type.clone();

                            // the cloned node has been changed. It now has a type
                            // Replace the original node in the node_map to preserve the change
                            node_map.insert(ast_node.id, ast_node);
                        }
                    }
                }

                // // LHS - dest/target parameter of the unary operator
                // let left_node_id_option = lhs_option;
                // if let Some(left_node_id) = left_node_id_option {

                //     let left_node = node_map.get(&left_node_id).unwrap();
                //     match left_node.node_type {
                //         _ => {
                //             todo!();
                //         }
                //     }
                // }

                // operator - the operator of the unary operation
                if let Some(operator_node_id) = operator_option {

                    let left_node = node_map.get(&operator_node_id).unwrap();
                    match left_node.node_type {

                        AstNodeType::Operator => {
                            match left_node.operator_type {
                                AstNodeOperatorType::AddrOf => {
                                    return DataType::DataTypePointer(Box::new(data_type));
                                }
                                AstNodeOperatorType::Increment => {
                                    return left_node.get_analyzed_data_type();
                                }
                                AstNodeOperatorType::Decrement => {
                                    return left_node.get_analyzed_data_type();
                                }
                                AstNodeOperatorType::Not => {
                                    return left_node.get_analyzed_data_type();
                                }
                                AstNodeOperatorType::Complement => {
                                    return rhs_data_type.clone();
                                }
                                AstNodeOperatorType::Dereference => {
                                    return DataType::DataTypePointer(Box::new(data_type));
                                }
                                _ => {
                                    todo!("Not implemented: '{:?}'", left_node.operator_type);
                                }
                            }
                        }

                        AstNodeType::PrefixOperator => {
                            match left_node.operator_type {
                                AstNodeOperatorType::Negate => todo!(),
                                AstNodeOperatorType::Complement => todo!(),
                                AstNodeOperatorType::Not => todo!(),
                                AstNodeOperatorType::Addition => todo!(),
                                AstNodeOperatorType::Subtraction => todo!(),
                                AstNodeOperatorType::Multiplication => todo!(),
                                AstNodeOperatorType::Division => todo!(),
                                AstNodeOperatorType::Remainder => todo!(),
                                AstNodeOperatorType::LessThan => todo!(),
                                AstNodeOperatorType::GreaterThan => todo!(),
                                AstNodeOperatorType::Equal => todo!(),
                                AstNodeOperatorType::NotEqual => todo!(),
                                AstNodeOperatorType::LessThanOrEqual => todo!(),
                                AstNodeOperatorType::GreaterThanOrEqual => todo!(),
                                AstNodeOperatorType::Assignment => todo!(),
                                AstNodeOperatorType::AddAssignment => todo!(),
                                AstNodeOperatorType::SubAssignment => todo!(),
                                AstNodeOperatorType::MulAssignment => todo!(),
                                AstNodeOperatorType::DivAssignment => todo!(),
                                AstNodeOperatorType::ModAssignment => todo!(),
                                AstNodeOperatorType::FunctionCall => todo!(),
                                AstNodeOperatorType::Cast => todo!(),
                                AstNodeOperatorType::Dereference => todo!(),
                                AstNodeOperatorType::AddrOf => todo!(),
                                AstNodeOperatorType::Increment => todo!(),
                                AstNodeOperatorType::PrefixIncrement => {
                                    return rhs_data_type;
                                }
                                AstNodeOperatorType::Decrement => todo!(),
                                AstNodeOperatorType::PrefixDecrement => todo!(),
                                AstNodeOperatorType::Dot => todo!(),
                                AstNodeOperatorType::Arrow => todo!(),
                                AstNodeOperatorType::SizeOf => todo!(),
                                AstNodeOperatorType::And => todo!(),
                                AstNodeOperatorType::Or => todo!(),
                                AstNodeOperatorType::Xor => todo!(),
                                AstNodeOperatorType::LeftShift => todo!(),
                                AstNodeOperatorType::RightShift => todo!(),
                                AstNodeOperatorType::BinaryAndAssignment => todo!(),
                                AstNodeOperatorType::BinaryOrAssignment => todo!(),
                                AstNodeOperatorType::BinaryXorAssignment => todo!(),
                                AstNodeOperatorType::LeftShiftAssignment => todo!(),
                                AstNodeOperatorType::RightShiftAssignment => todo!(),
                                AstNodeOperatorType::LogicalAnd => todo!(),
                                AstNodeOperatorType::LogicalOr => todo!(),
                                AstNodeOperatorType::NotApplicable => todo!(),
                            }
                        }

                        _ => {
                            todo!("Not implemented: '{:?}'", left_node.node_type);
                        }
                    }
                }

                return data_type;
            }

            AstNodeType::Binary => {
                return self.binary_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Operator => {
                todo!();
            }

            AstNodeType::PrefixOperator => {
                todo!();
            }

            AstNodeType::DataType => {
                let ts = self.type_system.borrow();

                let string_val = ast_node.string_val;
                // println!("[TCV] '{}'", string_val);
                assert_ne!(string_val, "");
                let data_type_option = ts.get(&string_val);
                assert!(data_type_option.is_some());
                return data_type_option.unwrap().clone();
            }

            AstNodeType::Declaration => {
                // LHS
                if let Some(left_node_id) = ast_node.lhs {
                    return self.visit(left_node_id, node_map, expected_return_data_type);
                }

                panic!();
            }

            AstNodeType::FunctionDeclaration => {
                return self.function_declaration_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::VariableDeclaration => {

                // DEBUG
                if self.debug {
                    println!("[TypeCheckingVisitor] [AstNodeType::VariableDeclaration] ----------------------------");
                    println!("{} {:?} file:{}, line:{}", ast_node.id, ast_node, ast_node.file, ast_node.line);
                }

                let mut data_type: DataType = DataType::DataTypeUnknown;

                //
                // The goal here is to
                // - create a symbol entry in the symbol table for a local variable
                // - to type check and name replace the initializer if there is an initializer
                //

                // DEBUG
                if self.debug {
                    print!("[TypeCheckingVisitor] VARIABLE_DECLARATION: {}: {:?}", ast_node.id, ast_node);
                }

                let mut symbol_table_entry = SymbolTableEntry::new();
                symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Variable;

                // if let Some(data_type_node_id) = ast_node.data_type {
                //     let data_type_node = node_map.get(&data_type_node_id).unwrap();
                //     // DEBUG
                //     if self.debug {
                //         print!("DATA_TYEP-NODE: {}: {:?}", data_type_node.id, data_type_node);
                //     }
                // }

                // check if the data type is boolean
                // if it is boolean, any non-zero assigned value is converted to
                // the defined value true which is the constant 1!
                let is_type_bool = false;

                let mut lhs_data_type: DataType = DataType::DataTypeUnknown;

                // data type
                if let Some(left_node_id) = ast_node.lhs {

                    // DEBUG
                    if self.debug {
                        println!("[TCV] left_node_id: {}", left_node_id);
                    }

                    lhs_data_type = self.visit(left_node_id, node_map, &DataType::DataTypeUnknown);

                    // figure out if RHS is a pointer!!!!
                    if let Some(right_ast_node_id) = ast_node.rhs {
                    let right_ast_node = node_map.get(&right_ast_node_id).unwrap();
                        //panic!("right_ast_node: {:?}", right_ast_node);
                        // detect the fact that this variable is a pointer
                        match &right_ast_node.node_type {
                            AstNodeType::Pointer => {
                                symbol_table_entry.is_pointer = true;
                                let inner_data_type = lhs_data_type;
                                lhs_data_type = DataType::DataTypePointer(Box::new(inner_data_type));
                                // DEBUG
                                if self.debug {
                                    println!("[TCV] lhs_data_type: {:?}", lhs_data_type);
                                }
                                symbol_table_entry.data_type = lhs_data_type.clone();
                            }
                            _ => {
                                // DEBUG
                                if self.debug {
                                    println!("[TCV] lhs_data_type: {:?}", lhs_data_type);
                                }
                                symbol_table_entry.data_type = lhs_data_type.clone();
                            }
                        }
                    }
                }

                // identifier (RHS) + pointer type
                let mut varname = String::from("");
                if let Some(right_node_id) = ast_node.rhs {

                    let right_node = node_map.get(&right_node_id).unwrap();
                    // DEBUG
                    if self.debug {
                        print!("[type_checking_visitor::VariableDeclaration] {}, {:?}", right_node.id, right_node);
                    }
                    varname = right_node.string_val.clone();
                    let initial_varname = right_node.initial_string_val.clone();

                    symbol_table_entry.name = varname.clone();
                    symbol_table_entry.initial_name = initial_varname.clone();

                    // detect the fact that this variable is a pointer
                    match &right_node.node_type {

                        AstNodeType::Pointer => {
                            symbol_table_entry.is_pointer = true;
                            // a pointer is neither an array nor a struct
                            symbol_table_entry.is_array = false;
                            symbol_table_entry.is_struct = false;

                            // this was inserted for res\C\samples\c_samples\struct_pointer_0.c
                            // Change the type. Replace 'base type' by 'pointer to base type' because
                            // when the expression is evaluated as the type_checking_visitor (this
                            // struct) visits the expression, types are compared and if one is a
                            // 'base type' and the other is a pointer to base type, then a nonsensical
                            // cast is inserted. Make both types 'pointer to base type' to prevent
                            // the cast.
                            let base_data_type = symbol_table_entry.data_type;
                            symbol_table_entry.data_type = DataType::DataTypePointer(Box::new(base_data_type));

                            data_type = symbol_table_entry.data_type.clone();
                        }

                        _ => {
                            // panic!("Unhandled NodeType: {:?}", &right_node.node_type);
                        }
                    }
                }

                // DEBUG
                if self.debug {
                    println!("[TypeCheckingVisitor] Inserting varname: '{}' -> symbol_table_entry:\n {:?}", varname, symbol_table_entry);
                }

                // add identifier into symbol table
                assert_ne!(symbol_table_entry.data_type, DataType::DataTypeUnknown);
                self.symbol_table.borrow_mut().insert(varname, symbol_table_entry);

                //
                // EXPRESSION - initialization expression (initializer, variable is initialized at declaration)
                //

                // perform semantic analysis of the initialization expression
                // replace variable names with the unique variable names from
                // the map stored inside the variable_naming_source
                let rhs_data_type: DataType;
                if let Some(expression_node_id) = ast_node.expression {

                    // DEBUG
                    let expression_ast_node = node_map.get(&expression_node_id).unwrap();
                    if self.debug {
                        print!("[TypeCheckingVisitor] Expression AstNode: {:?}", expression_ast_node);
                    }

                    // DEBUG
                    if is_type_bool {
                        rhs_data_type = self.visit(expression_node_id, node_map, &DataType::DataTypeBool);
                    } else {
                        rhs_data_type = self.visit(expression_node_id, node_map, &lhs_data_type);
                    }
                }

                // DEBUG
                if self.debug {
                    println!("lhs_data_type: {:?}", lhs_data_type);
                    println!("rhs_data_type: {:?}", lhs_data_type);
                }

                return data_type;
            }

            AstNodeType::StructureDeclaration => {
                // DEBUG
                if self.debug {
                    println!("{} {:?}", ast_node.id, ast_node);
                }

                //let string_val = ast_node.string_val.to_lowercase();
                let string_val = ast_node.string_val.clone();

                //println!("string_val: {}", string_val);
                //if self.type_system.borrow_mut().contains_key("Date") {
                //    println!("test");
                //}

                return self.type_system.borrow_mut().get(&string_val).unwrap().clone();
            }

            AstNodeType::EnumDeclaration => {
                // DEBUG
                if self.debug {
                    println!("{} {:?}", ast_node.id, ast_node);
                    println!("ast_node.string_val: '{}'", ast_node.string_val);
                }
                return DataType::DataTypeInt;
            }

            AstNodeType::ParameterDeclaration => {
                // DEBUG
                if self.debug {
                    println!("[AstNodeType::ParameterDeclaration] ------------------------");
                    println!("{} {:?} file:{}, line:{}", ast_node.id, ast_node, ast_node.file, ast_node.line);
                }

                let mut is_pointer: bool = false;
                let analyzed_data_type = ast_node.get_analyzed_data_type();

                // DEBUG
                if self.debug {
                    println!("analyzed_data_type: {:?}", analyzed_data_type);
                }

                match analyzed_data_type {
                    DataType::DataTypePointer(_) => {
                        is_pointer = true;
                    }
                    _ => {

                    }
                }

                let mut param_name = String::new();
                let mut initial_param_name = String::new();

                // LHS
                if let Some(left_node_id) = ast_node.lhs {

                    // println!("[TCV] left_node_id: {}", left_node_id);

                    let left_node = node_map.get(&left_node_id).unwrap().clone();

                    // println!("[TCV] left_node: {:?}", left_node);

                    param_name = left_node.string_val.clone();
                    initial_param_name = left_node.initial_string_val.clone();
                }

                //let param_name: String = ast_node.string_val.clone();
                //let initial_param_name: String = ast_node.initial_string_val.clone();

                let mut data_type: DataType = DataType::DataTypeUnknown;

                // RHS
                if let Some(right_node_id) = ast_node.rhs {

                    let mut right_node = node_map.get(&right_node_id).unwrap().clone();

                    // DEBUG
                    if self.debug {
                        println!("[TCV] RHS: {} {:?} file:{}, line:{}",
                            right_node.id, right_node, right_node.file, right_node.line);
                    }

                    data_type = self.visit(right_node_id, node_map, expected_return_data_type);

                    // DEBUG
                    if self.debug {
                        println!("[TCV] RHS data_type: {:?}", data_type);
                    }

                    // Assert
                    assert_ne!(data_type, DataType::DataTypeUnknown);

                    // DEBUG
                    if self.debug {
                        println!("[TCV] data_type: {}", data_type);
                    }

                    if is_pointer {
                        data_type = DataType::DataTypePointer(Box::new(data_type.clone()));
                    }

                    right_node.set_analyzed_data_type(data_type.clone());

                    // update changed node
                    node_map.insert(right_node.id, right_node);
                }

                // DEBUG
                if self.debug {
                    println!("[TCV::visit()::ParameterDeclaration] param.param_name: '{}'", param_name);
                    println!("[TCV::visit()::ParameterDeclaration] param.initial_param_name: '{}'", initial_param_name);
                    println!("[TCV::visit()::ParameterDeclaration] param.data_type: '{}'", data_type);
                }

                // SymbolTable entry
                //
                //

                assert!(param_name.len() > 0, "Need param_name!");
                assert!(initial_param_name.len() > 0, "Need initial_param_name!");

                let mut symbol_table_entry = SymbolTableEntry::new();
                symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Variable;
                symbol_table_entry.name = param_name.clone();
                symbol_table_entry.initial_name = initial_param_name.clone();
                symbol_table_entry.data_type = data_type.clone();

                // set pointer flag
                match analyzed_data_type {
                    DataType::DataTypePointer(_) => {
                        symbol_table_entry.is_pointer = true;
                    }
                    _ => {

                    }
                }

                // DEBUG
                if self.debug {
                    println!("[TCV::visit()] symbol_table_entry: {:?}", symbol_table_entry);
                }

                assert_ne!(symbol_table_entry.data_type, DataType::DataTypeUnknown,
                    "[TCV::visit()] SymbolTableEntry needs a type!");

                // add identifier into symbol table
                self.symbol_table.borrow_mut().insert(param_name, symbol_table_entry);

                // need analyzed type for tacky visitor
                match analyzed_data_type {
                    DataType::DataTypeUnknown => {
                        ast_node.set_analyzed_data_type(data_type.clone());
                        node_map.insert(ast_node.id, ast_node);
                    }
                    _ => {

                    }
                }

                return data_type.clone();
            }

            AstNodeType::VariadicParameterDeclaration => {
                todo!();
            }

            AstNodeType::Statement => {
                // LHS
                if let Some(left_node_id) = ast_node.lhs {
                    return self.visit(left_node_id, node_map, expected_return_data_type);
                }
                panic!();
            }

            AstNodeType::Block => {
                return self.block_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::BlockItem => {
                return self.block_item_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Conditional => {
                return self.conditional_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Compound => {
                // LHS
                if let Some(left_node_id) = ast_node.lhs {
                    return self.visit(left_node_id, node_map, expected_return_data_type);
                }
                todo!();
            }

            AstNodeType::While => {
                return self.while_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::DoWhile => {
                return self.do_while_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::For => {
                return self.for_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::FunctionCall => {
                return self.function_call_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::StorageClassSpecifier => {
                todo!();
            }

            AstNodeType::Pointer => {
                // println!("ast_node: {:?}", ast_node);
                if let Some(rhs_id) = ast_node.rhs {
                    let rhs_ast_node = node_map.get(&rhs_id).unwrap();
                    let type_as_string = rhs_ast_node.string_val.clone();
                    let inner_data_type = DataType::from_str(&type_as_string).expect("Need a type!");
                    return DataType::DataTypePointer(Box::new(inner_data_type));
                }
                todo!();
            }

            AstNodeType::Switch => {
                return self.switch_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::Case => {
                //
                // expression
                //

                if let Some(expression_id) = ast_node.expression {
                    self.visit(expression_id, node_map, expected_return_data_type);
                }

                //
                // Body Statement - block_items (cases and a default statement)
                //

                // BLOCK_ITEMS - instructions and declarations
                for i in 0..ast_node.block_items.len() {
                    let idx = ast_node.block_items.len()-1-i;
                    let block_item_id = ast_node.block_items[idx];
                    self.visit(block_item_id, node_map, expected_return_data_type);
                }

                return DataType::DataTypeUnknown;
            }

            AstNodeType::Default => {
                // BLOCK_ITEMS - instructions and declarations
                for i in 0..ast_node.block_items.len() {
                    let idx = ast_node.block_items.len()-1-i;
                    let block_item_id = ast_node.block_items[idx];
                    self.visit(block_item_id, node_map, expected_return_data_type);
                }

                return DataType::DataTypeUnknown;
            }

            AstNodeType::Break => {
                // todo!();
                return DataType::DataTypeUnknown;
            }

            AstNodeType::Continue => {
                // todo!();
                return DataType::DataTypeUnknown;
            }

            AstNodeType::EmptyStatement => {
                return DataType::DataTypeUnknown;
            }

            AstNodeType::SingleInit => {
                // LHS
                if let Some(left_node_id) = ast_node.lhs {
                    return self.visit(left_node_id, node_map, expected_return_data_type);
                }
                todo!();
            }

            AstNodeType::CompoundInit => {
                return DataType::DataTypeUnknown;
            }

            AstNodeType::Subscript => {
                return self.subscript_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::MemberDeclaration => {
                todo!();
            }

            AstNodeType::Arrow | AstNodeType::Dot => {
                return self.arrow_dot_handler(ast_node.id, node_map, expected_return_data_type);
            }

            AstNodeType::AssignmentOperator => {
                todo!();
            }

            AstNodeType::Unknown => {
                todo!();
            }

            AstNodeType::AddAssignment => {
                todo!();
            }

            AstNodeType::Typedef => {
                // DEBUG
                if self.debug {
                    println!("-----------------------------------------------------------");
                    println!("[AstNodeType::Typedef] {} {:?}", ast_node.id, ast_node);
                }

                let rhs_node_id = ast_node.rhs.unwrap();
                let rhs_node = node_map.get(&rhs_node_id).unwrap();
                // println!("rhs_node.string_val: '{:?}'", rhs_node.string_val);

                let lhs_node_id = ast_node.lhs.unwrap();
                let lhs_node = node_map.get(&lhs_node_id).unwrap();
                // println!("lhs_node.string_val: '{:?}'", lhs_node.string_val);
                // println!("lhs_node '{:?}'", lhs_node);

                // DEBUG
                if self.debug {
                    println!("[TypeCheckingVisitor::pub fn visit][AstNodeType::Typedef] lhs_node.string_val: '{:?}'", lhs_node.string_val);
                }

                let split_result = lhs_node.string_val.split_once(char::is_whitespace);
                if let Some(split_result_touple) = split_result {

                    let ts = self.type_system.borrow_mut();
                    let data_type = ts.get(split_result_touple.1);

                    return data_type.unwrap().clone();

                } else {

                    let ts = self.type_system.borrow_mut();
                    let data_type = ts.get(&lhs_node.string_val.to_lowercase());

                    return data_type.unwrap().clone();
                }
            }

            AstNodeType::TypeSpecifier(type_name) => {
                // DEBUG
                if self.debug {
                    println!("[TCV] type_name: '{}'", type_name);
                }
                let ts = self.type_system.borrow_mut();

                let type_name_temp: String;
                if LOWER_CASE_TYPES {
                    type_name_temp = type_name.clone().to_lowercase();
                } else {
                    type_name_temp = type_name.clone();
                }

                if !ts.contains_key(&type_name_temp) {
                    panic!("[TCV] Type is not known: {:?}", &type_name);
                }

                if LOWER_CASE_TYPES {
                    ts.get(&type_name.to_lowercase()).unwrap().clone()
                } else {
                    ts.get(&type_name).unwrap().clone()
                }
            }

            AstNodeType::InlineAssembly => {
                // do not visit this node
                return DataType::DataTypeUnknown;
            }

            _ => {
                todo!("TODO: Handle DataType: '{:?}'", ast_node.node_type);
            }
        }
    }
}


/*
                let addr_of_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                let mut addr_of_ast_node = AstNode::new(addr_of_ast_node_id);
                addr_of_ast_node.node_type = AstNodeType::Expression;
                addr_of_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                addr_of_ast_node.lhs = ast_node.rhs.clone();

                node_map.insert(addr_of_ast_node.id, addr_of_ast_node);

                // insert AddrOf node into the AST!
                let addrof_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

                let mut addrof_ast_node = AstNode::new(addrof_ast_node_id);
                addrof_ast_node.node_type = AstNodeType::Unary;
                addrof_ast_node.operator_type = AstNodeOperatorType::AddrOf;
                // addrof_ast_node.lhs = Some(addr_of_ast_node_id);
                //addrof_ast_node.rhs = Some(ast_node.rhs.unwrap()); // RHS is the variable or literal (value element) which needs casting
                addrof_ast_node.lhs = Some(addr_of_ast_node_id);
                addrof_ast_node.rhs = Some(addr_of_ast_node_id);
                addrof_ast_node.operator = None;
                addrof_ast_node.set_analyzed_data_type(lhs_data_type.clone()); // analyzed_data_type is the type to cast into
                // addrof_ast_node.parent_id = Some(ast_node.id);
                addrof_ast_node.parent_id = None;
                // TODO insert correct file and line
                addrof_ast_node.file = String::from("test.c");
                addrof_ast_node.line = 999;
                addrof_ast_node.string_val = String::from(format!("{} -> {}", rhs_data_type, expected_return_data_type));
                addrof_ast_node.src_data_type = rhs_data_type.clone();
                addrof_ast_node.dst_data_type = expected_return_data_type.clone();

                assert_ne!(addrof_ast_node.src_data_type, DataType::DataTypeUnknown);
                assert_ne!(addrof_ast_node.src_data_type, DataType::DataTypeVoid);

                assert_ne!(addrof_ast_node.dst_data_type, DataType::DataTypeUnknown);
                assert_ne!(addrof_ast_node.dst_data_type, DataType::DataTypeVoid);

                node_map.insert(addrof_ast_node_id, addrof_ast_node);

                // the right node becomes child of the new middle node
                right_node.parent_id = Some(addrof_ast_node_id);
                // update right node
                node_map.insert(right_node.id, right_node);

                // // DEBUG
                // if self.debug {
                //     println!("{}", addrof_ast_node_id);
                //     println!("{:?}", ast_node); // parent
                //     println!("{:?}", addrof_ast_node); // new middle
                //     println!("{:?}", left_node); // child
                // }

                // clone parent, insert new RHS, update parent in hashmap
                let mut ast_node_clone = ast_node.clone();
                ast_node_clone.rhs = Some(addrof_ast_node_id);
                node_map.insert(ast_node_clone.id, ast_node_clone);
            */
use std::cell::RefCell;

use std::fmt::{self, Display};

use std::sync::atomic::AtomicUsize;
use crate::Ordering;

use std::collections::{HashMap, HashSet, BTreeSet, BTreeMap};

use core::error::Error;

// https://stackoverflow.com/questions/32935808/generate-sequential-ids-for-each-instance-of-a-struct
//static VAR_COUNTER: AtomicUsize = AtomicUsize::new(0);

//
// he VariableNamingSource is used to
// output unique variable names and maintains a map from user choosen
// varible name to unique variable name.
//
// The VariableNamingSource maintains a stack of mappings
// between user choosen varible name to unique variable name.
// This stack of mappings is used to implement block scopes in which
// variables can be defined and are valid only within the scope they
// are defined in.
//

struct VarnameMapEntry {

    initial_varname: String,

    varname: String,

    // If a variable was declared in the current scope, it is new by defintion.
    // If a entry is originating from lower down the stack it is not new by definition.
    is_new: bool,

     // used to control whether the user-choosen identifier is replaced by an artificial
     // unique name (for local variables) or if it is kept (for global symbols such as
     // functions that need to have the same name accross compilation units so the linker can link them)
    is_external_linkage: bool,
}

impl Clone for VarnameMapEntry {
    fn clone(&self) -> Self {
        VarnameMapEntry {
            initial_varname: self.initial_varname.clone(),
            varname: self.varname.clone(),
            is_new: false, // make the clone an old instance by default
            is_external_linkage: false,
        }
    }
}

impl fmt::Debug for VarnameMapEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        write!(f, "VarnameMapEntry {{\n").expect("Write failed!");
        write!(f, "  initial_varname: {:?}\n", &self.initial_varname).expect("Write failed!");
        write!(f, "  varname: {:?}\n", &self.varname).expect("Write failed!");
        write!(f, "  is_new: {}\n", &self.is_new).expect("Write failed!");
        write!(f, "  is_external_linkage: {}\n", &self.is_external_linkage).expect("Write failed!");
        write!(f, "}}\n").expect("Write failed!");

        Ok(())
    }
}

pub struct VariableNamingSource {
    label: String,
    varname_map_stack: Vec::<RefCell<HashMap::<String, VarnameMapEntry>>>, // vector/stack of varname maps
    VAR_COUNTER: AtomicUsize,
    debug: bool,
}

impl VariableNamingSource {

    pub fn new(label_param: String) -> VariableNamingSource {
        let instance = VariableNamingSource {
            label: label_param.clone(),
            varname_map_stack: Vec::<RefCell<HashMap::<String, VarnameMapEntry>>>::new(),
            VAR_COUNTER: AtomicUsize::new(0),
            debug: false,
        };

        instance
    }

    // creates a copy of the current varname_map, sets all variable to new = false
    // and pushes the new varname_map onto the stack
    pub fn enter_scope(&mut self) {
        // DEBUG
        // println!("[VariableNamingSource::enter_scope]");

        let mut varname_map = HashMap::<String, VarnameMapEntry>::new();

        // adding a new scope means copying the current scope and setting
        // all variables to the state is_new = false
        let stack_size = self.varname_map_stack.len();
        if stack_size > 0 {
            let varname_map_old = self.varname_map_stack[stack_size - 1].borrow();
            varname_map = varname_map_old.clone();
        }

        let ref_cell = RefCell::new(varname_map);
        self.varname_map_stack.push(ref_cell);
    }

    pub fn exit_scope(&mut self) {
        // DEBUG
        // println!("[VariableNamingSource::exit_scope]");

        self.varname_map_stack.pop();
    }

    // checks a user-choosen varname if contained inside the varname_map
    // or if the user-choosen varname has never been processed before
    pub fn is_variable_name_defined(&mut self, varname: &String) -> bool {

        // DEBUG
        if self.debug {
            println!("[is_variable_name_defined:{}] varname:'{}'", self.label, varname);
        }

        // look into the topmost map
        // (which automatically contains ALL variable from ALL levels! No need to go down the stack)
        if let Some(varname_map_refcell) = self.varname_map_stack.last() {

            let varname_map = varname_map_refcell.borrow_mut();
            if varname_map.contains_key(varname) {

                if let Some(entry) = varname_map.get(varname) {

                    // I do not understand this any more! Re-read the chapter (Nora Sandler) about
                    // external variables
                    //
                    // // CONFLICT:
                    // // A variable name is checked.
                    // // if the variable name is newly defined in this scope and
                    // // at the same time has no external linkage
                    // // (= this means it refers to another object which has that name already!)
                    // //
                    // // More information: Nora Sandler, page 174ff
                    // return entry.is_new && !entry.is_external_linkage;

                    // variable is defined
                    // DEBUG
                    if self.debug {
                        println!("[is_variable_name_defined:{}] varname:'{}' is defined!", self.label, varname);
                    }
                    return true;
                }
            }
        }

        // not defined
        // DEBUG
        if self.debug {
            println!("[is_variable_name_defined:{}] varname:'{}' is NOT defined!", self.label, varname);
        }
        false
    }

    // enum Result<T, E> {
    //  Ok(T),
    //  Err(E),
    // }
    pub fn get_replaced_variable_name(&mut self, varname: &String) -> Result<String, String> {

        // retrieve the topmost variable name map
        let stack_size = self.varname_map_stack.len();
        if stack_size > 0 {
            let varname_map = self.varname_map_stack[stack_size - 1].borrow();

            // DEBUG
            // println!("[VariableNamingSource::get_replaced_variable_name] Trying to resolve variable: \"{}\" ...", varname);

            if !varname_map.contains_key(varname) {
                return Err(format!("Variable \"{}\" not defined!", varname).into());
            }

            let resolved_var_name = varname_map.get(varname).unwrap().varname.clone();

            // DEBUG
            // println!("[VariableNamingSource::get_replaced_variable_name] Resolved variable: \"{}\" to \"{}\"", varname, resolved_var_name);

            return Ok(resolved_var_name);
        }

        return Err(format!("Variable \"{}\" not defined!", varname).into());
    }

    pub fn new_temp_var(&mut self) -> String {

        let temp_var_id = self.VAR_COUNTER.fetch_add(1, Ordering::SeqCst);

        //// DEBUG
        //if temp_var_id == 298 {
        //    println!("[VarnameMapEntry::new_temp_var] {}", &temp_var_id);
        //}

        let mut t = String::from("tmp.");
        t.push_str(temp_var_id.to_string().as_str());

        t
    }

    pub fn new_user_defined_var(&mut self, varname: &String) -> String {

        // DEBUG
        if self.debug {
            println!("[new_user_defined_var] varname:'{}'", varname);
        }

        let in_use = self.is_variable_name_defined(&varname);
        if in_use {
            panic!("[new_user_defined_var] Variable Name \"{}\" is used already!", varname);
        }

        let temp = self.VAR_COUNTER.fetch_add(1, Ordering::SeqCst);

        let mut new_unique_varname = String::from(self.label.clone());
        new_unique_varname.push_str(temp.to_string().as_str());

        // map var name to new temp name
        if let Some(varname_map) = self.varname_map_stack.last() {

            let varname_map_entry: VarnameMapEntry = VarnameMapEntry {
                initial_varname: varname.clone(),
                varname: new_unique_varname.clone(),
                is_new: true, // new define
                is_external_linkage: false, // a variable is NOT external linkage by default
            };

            // DEBUG
            if self.debug {
                println!("[new_user_defined_var] Mapping: '{}' to '{:?}'", varname, &varname_map_entry);
            }

            varname_map.borrow_mut().insert(varname.clone(), varname_map_entry);
        } else {
            panic!("[new_user_defined_var] Not inserting!")
        }

        new_unique_varname
    }

    pub fn new_function_declaration(&mut self, func_name: &String) -> String
    {
        // if the function declaration has external linkage, then do not change the name but
        // keep the user-choosen name so that the linker can correlate the name in other
        // libraries and object files

        // TODO: if there is a variable name that matches the function name
        // and the variable has no linkage, then it is not allowed to reuse
        // that name, since it refers to a different object and a single name
        // is not enough to make the objects unique!

        // let in_use = self.is_variable_name_defined(&func_name);
        // if in_use {
        //     //panic!("[VNS][ERR] Function name \"{}\" is used already!", func_name);
        //     println!("[VNS][WARN] Function name \"{}\" is used already!", func_name);
        // }

        // map var name to new temp name
        if let Some(varname_map) = self.varname_map_stack.last() {

            let varname_map_entry: VarnameMapEntry = VarnameMapEntry {
                initial_varname: func_name.clone(),
                varname: func_name.clone(),
                is_new: true, // new define
                is_external_linkage: true, // a function is external linkage by default
            };
            varname_map.borrow_mut().insert(func_name.clone(), varname_map_entry);
        }

        func_name.clone()
    }

    pub fn print_variable_naming_source(&mut self) {

        if self.varname_map_stack.is_empty() {
            println!("Empty variable naming source!");
            return;
        }

        for varname_map_entry_ref_cell in self.varname_map_stack.iter_mut() {

            let varname_map_entry = varname_map_entry_ref_cell.borrow_mut();

            println!("{:?}", &varname_map_entry);
        }
    }
}
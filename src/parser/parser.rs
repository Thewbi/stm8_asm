use std::rc::Rc;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, BTreeSet, BTreeMap};

use std::fs::File;

use std::hash::Hash;
use std::io::BufReader;
use std::io::BufRead;

use std::fmt;
use std::fmt::Display;
use std::fmt::Debug;

use std::str::FromStr;

use std::{
    sync::atomic::{AtomicUsize, Ordering}
};

use crate::c_ast::ast_node_id_counter::AST_NODE_ID_COUNTER;

use crate::common::data_type::DataType;
use crate::common::struct_decl::StructDecl;
use crate::common::struct_decl::StructDeclMember;
use crate::common::symbol_table;
use crate::common::symbol_table::SymbolTable;
use crate::common::symbol_table::SymbolTableEntry;
use crate::common::symbol_table::SymbolTableEntryType;

use crate::parser::rule::Rule;
use crate::parser::rule::RuleElement;

use crate::parser::parser::ParseStackElementType::StateId;

use crate::parser::grammar_state::GrammarState;

use crate::c_ast::ast_node::AstNode;
use crate::c_ast::ast_node::AstNodeType;
use crate::c_ast::ast_node::AstNodeOperatorType;
use crate::c_ast::ast_node::from_data_type;

pub struct Transition<T>(pub usize, pub RuleElement<T>);

pub const LOWER_CASE_TYPES: bool = false;

static DEBUG_NODE_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
pub struct DebugNode {
    pub id: usize,
    pub label: String,
}

impl DebugNode {
    pub fn new(id_param: usize, label_param: String) -> Self {
        DebugNode {id: id_param, label: label_param}
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParseTableCell<T> {

    // ACTION-Part
    Shift(T),
    Reduce(T),
    Accept,

    // GOTO-Part
    Goto(T),
}

impl<T: Display> fmt::Debug for ParseTableCell<T> {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self {

            // ACTION-Part
            ParseTableCell::Shift(target) => {
                write!(f, "Shift {}", target).expect("Write failed!");
            },
            ParseTableCell::Reduce(target) => {
                write!(f, "Reduce {}", target).expect("Write failed!");
            },
            ParseTableCell::Accept=> {
                write!(f, "Accept").expect("Write failed!");
            },

            // GOTO-Part
            ParseTableCell::Goto(target) => {
                write!(f, "Goto {}", target).expect("Write failed!");
            },
        }

        Ok(())
    }
}

#[derive(Clone)]
pub struct ParseStackElement<T: std::fmt::Display> {
    pub element_type: ParseStackElementType<T>,
    pub data: String,

    // DEBUGs
    pub file: String,
    pub line: usize,
}

impl<T: Display + std::fmt::Debug> fmt::Debug for ParseStackElement<T> {

    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {

        match &self.element_type {

            ParseStackElementType::RuleElement(RuleElement::Terminal(rule_element_data)) => {
                write!(f, "{:?}", rule_element_data).expect("Write failed!");
            }

            ParseStackElementType::RuleElement(RuleElement::NonTerminal(rule_element_data)) => {
                write!(f, "{:?}", rule_element_data).expect("Write failed!");
            }

            StateId(state_id) => {
                write!(f, "{:?}", state_id);
            }

            _ => {
                panic!();
            }

        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
pub enum ParseStackElementType<T: std::fmt::Display> {
    RuleElement(RuleElement<T>),
    StateId(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParserMode {
    InlineAssembly,
    Default
}
pub struct Parser<T> {
    pub parse_table: HashMap::<usize, HashMap::<RuleElement<T>, ParseTableCell<usize>>>,
    pub stack: Vec::<ParseStackElement<String>>,
    pub collapse_nodes: bool,
    pub print_rule_reduction: bool,

    // TYPEDEF HANDLING
    pub typedef_found: bool,
    pub last_type_specifier: String,
    pub last_source_type: String,
    pub is_typedef_active: bool,
    pub lexer_produce_type_name: bool,

    // type table / type system
    pub type_system: Rc<RefCell<HashMap::<String, DataType>>>,
    symbol_table: Rc<RefCell<SymbolTable>>,
    struct_decl: StructDecl,

    // enum
    automatic_enum_index: i32,

    // AST
    pub construct_ast: bool,
    pub ast_stack: Vec::<usize>,
    child_counter: usize,
    parameter_counter: usize,
    direct_declarator_counter: usize,
    struct_field_counter: usize,

    pub parser_mode: ParserMode,
    pub inline_assembly_ast_node: AstNode,

    // TODO: improve the parser/lexer API.
    // Currently the lexer always needs a parser to function.
    // To keep the parser from processing during testing, this flag diables the parser.
    pub disabled: bool,
    inline_assembly_list: Vec::<usize>,
}

// this mod has been created to split the parser into several files
mod parser_handlers;

pub trait ParserTrait<T> {

    // passes a token (parameter: terminal_token_rule_element) to the parser.
    // The parser will now perform one or more steps until it is ready for the next token.
    // it will consume the token which completes a production rule.
    // Then it will potentially perform many reduction operations because one rule reduction
    // may lead to another and so on ...
    fn provide_input(&mut self,
        rule_map: &BTreeMap<usize, Rule<String>>,
        step: &mut usize,
        terminal_token_rule_element: &RuleElement<String>,
        terminal_value: &String,
        string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        node_map: &mut Box<HashMap::<usize, AstNode>>
    ) -> usize;

    // removes the current node from the stack and replaces it by a new node,
    // inserting a transition line and a line for the new node.
    fn node_to_node(&mut self,
        label: &str,
        rule_id: usize,
        string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>
    ) -> usize;

    // Given some input symbol, the current stack of parse elements looks at the topmost stack element.
    // A stack element can either can either be a rule or a state id.
    //
    // If the topmost stack element is a state_id, retrieves the parse table row for that state from the parse table.
    // Retrieve the entry that the parse table row stores for the current input.
    // The entry can either be GOTO, SHIFT, REDUCE or no entry is available in the parse table row!
    // SHIFT:   the old stack elements remain unchanged but the input is pushed.
    //          Afterwards the new state id is pushed. The SHIFT stack element internally stores that next state id.
    // REDUCE:  the stack entry of type reduce contains the id of the production rule to reduce.
    //          For each element on the RHS of the production rule a pair of { state id and terminal } is removed from the
    //          parse stack and the LHS of the reduced rule is pushed. (no state id is pushed!)
    //
    // If the topmost stack element is a production rule, then the state id stored below that production rule on the stack
    // is retrieved. Starting with this state id, a parse trable row is retrieved from the parse table and the rule,
    // from the top of the stack, is resolved from within the parse table row. This means the new input is not consumed at all!
    //
    // If the parse table row contains no entry for the current input, ???
    //
    // ...
    fn consume(&mut self,
        input: RuleElement<String>,
        terminal_value: &String,
        rule_map: &BTreeMap<usize, Rule<String>>,
        string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        step: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>
    ) -> bool;
}

impl Parser<String> {

    pub fn new(
        parse_table_param: HashMap::<usize, HashMap::<RuleElement<String>, ParseTableCell<usize>>>,
        type_system_param: Rc<RefCell<HashMap::<String, DataType>>>,
        symbol_table_param: Rc<RefCell<SymbolTable>>) -> Self
    {
        let mut parser = Parser {
            parse_table: parse_table_param,
            stack: Vec::<ParseStackElement<String>>::new(),
            collapse_nodes: false, // if true, nodes that point to a single node only are not output to the dot graph

            // print_rule_reduction: true,
            print_rule_reduction: false, // outputs all rules as they are reduced!

            // TYPEDEF HANDLING
            typedef_found: false,
            last_type_specifier: String::new(),
            last_source_type: String::new(),
            is_typedef_active: false,
            lexer_produce_type_name: false,

            // Types
            type_system: type_system_param,
            struct_decl: StructDecl::new(),

            // Symbols
            symbol_table: symbol_table_param,

            // enum
            automatic_enum_index: 0,

            // AST
            construct_ast: true,
            ast_stack: Vec::<usize>::new(),
            child_counter: 0,
            parameter_counter: 0,
            direct_declarator_counter: 0,
            struct_field_counter: 0,

            parser_mode: ParserMode::Default,
            inline_assembly_ast_node: AstNode::new(0usize),

            // DEBUG
            disabled: false,

            inline_assembly_list: Vec::<usize>::new(),
        };

        let t1 = ParseStackElementType::<String>::StateId(0);
        let e1 = ParseStackElement {
            element_type: t1,
            data: String::from(""),
            file: String::new(),
            line: 0
        };
        parser.stack.push(e1);

        parser
    }

    fn ast_stack_pop(&mut self) -> Option<usize> {
        self.ast_stack.pop()
    }

    fn ast_stack_peek(&mut self) -> usize {
        let top_ast_node_id = self.ast_stack.get(0).unwrap();
        let ast_stack_len = self.ast_stack.len();
        if ast_stack_len == 0 {
            panic!("Cannot peek on empty stack!");
        }
        let top_ast_node_id = self.ast_stack.get(ast_stack_len-1).unwrap();
        return *top_ast_node_id;
    }

    fn increment_child_counter(&mut self) {
        self.child_counter = self.child_counter + 1;
    }

    fn decrement_child_counter(&mut self) {
        self.child_counter = self.child_counter - 1;
    }

    fn reset_child_counter(&mut self) {
        self.child_counter = 0;
    }

    // Given some input symbol, the current stack of parse elements
    // looks at the topmost stack element.
    // A stack element can either can either be a rule or a state id.
    //
    // If the topmost stack element is a state_id, retrieves the parse table
    // row for that state
    // from the parse table.
    // Retrieve the entry that the parse table row stores for the current input.
    // The entry can either be GOTO, SHIFT, REDUCE or no entry is available in
    // the parse table row!
    // SHIFT:   the old stack elements remain unchanged but the input is pushed.
    //          Afterwards the new state id is pushed. The SHIFT stack element
    //          internally stores that next state id.
    // REDUCE:  the stack entry of type reduce contains the id of the production
    //          rule to reduce.
    //          For each element on the RHS of the production rule a pair of
    //          { state id and terminal } is removed from the parse stack and the
    //          LHS of the reduced rule is pushed. (no state id is pushed!)
    //
    // If the topmost stack element is a production rule, then the state id stored
    // below that production rule on the stack is retrieved. Starting with this
    // state id, a parse trable row is retrieved from the parse table and the rule,
    // from the top of the stack, is resolved from within the parse table
    // row. This means the new input is not consumed at all!
    //
    // If the parse table row contains no entry for the current input, ???
    //
    // ...
    //
    // RETURNS: true if something has been consumed
    pub fn consume(&mut self,
        token: RuleElement<String>, // this is the token produced by the lexer
        terminal_value: &String,
        rule_map: &BTreeMap<usize, Rule<String>>,
        string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        step: usize,
        node_map: &mut Box<HashMap<usize, AstNode>>,
        file: &String,
        line: usize) -> bool
    {
        // DEBUG for testing the preprocessor,
        // because the API is not flexible enough and
        // always needs a parser, this parser can be disabled
        if self.disabled {
            return true;
        }

        // let debug = true;
        let debug = false;

        // DEBUG
        if debug {
            println!("[Parser::consume()] token: {}", &token);
        }

        match &token {
            RuleElement::NonTerminal(val) => {
                // todo!();
            }
            RuleElement::Terminal(val) => {
                // println!("[Parser::consume()] terminal: '{:?}', terminal_value: '{}'", token, terminal_value);
                if val == "INLINE_ASM_A" || val == "INLINE_ASM_B" {

                    //
                    // Execute Enter Inline Assembly
                    //

                    // println!("[Parser::consume()] Execute Enter Inline Assembly!");

                    // change parse mode temporarily
                    self.parser_mode = ParserMode::InlineAssembly;

                    // DEBUG
                    // self.print_ast_stack(node_map);

                    /**/
                    // check if the inline assembly node is part of a function declaration
                    // If so, the amount of instructions in the function declaration
                    // needs to be incremented

                    let mut function_found: bool = false;

                    for i in 0..self.ast_stack.len() {
                        let ast_node_id = self.ast_stack.get(i).unwrap();
                        let ast_node = node_map.get(&ast_node_id).unwrap();
                        if ast_node.node_type == AstNodeType::FunctionDeclaration {
                            function_found = true;
                            break;
                        }
                    }

                    if !function_found {
                        //todo!("Inline Assembly used outside function!");
                    }

                    //
                    // insert AST node
                    //

                    // Inline Assembly AST node
                    self.inline_assembly_ast_node = AstNode::new(self.get_new_ast_node_id());
                    self.inline_assembly_ast_node.node_type = AstNodeType::InlineAssembly;
                    self.inline_assembly_ast_node.file = file.clone();
                    self.inline_assembly_ast_node.line = line;

                    self.ast_stack.push(self.inline_assembly_ast_node.id);
                    node_map.insert(self.inline_assembly_ast_node.id, self.inline_assembly_ast_node.clone());

                    // DEBUG
                    if debug {
                        self.print_ast_stack(node_map);
                    }

                    // because of Rule 187
                    // compound_statement -> OPENING_CURLY_BRACKET declaration_or_statement_list CLOSING_CURLY_BRACKET
                    // the variable self.child_counter needs to be incremented or otherwise the
                    // inline_assembly node will not be copied into the function declaration body
                    if function_found {
                        self.increment_child_counter();
                    }


/*
                    // Inline Assembly AST node
                    self.inline_assembly_ast_node = AstNode::new(self.get_new_ast_node_id());
                    self.inline_assembly_ast_node.node_type = AstNodeType::InlineAssembly;
                    self.inline_assembly_ast_node.file = file.clone();
                    self.inline_assembly_ast_node.line = line;

                    // self.ast_stack.push(self.inline_assembly_ast_node.id);
                    node_map.insert(self.inline_assembly_ast_node.id, self.inline_assembly_ast_node.clone());

                    self.inline_assembly_list.push(self.inline_assembly_ast_node.id);
*/
                    // do not forward the token to the parser code
                    return true;
                }

                if self.parser_mode == ParserMode::InlineAssembly {
                    if val == "CLOSING_CURLY_BRACKET" {

                        //
                        // Execute Exit Inline Assembly
                        //

                        self.parser_mode = ParserMode::Default;

                        // println!("[Parser::consume()] Execute Exit Inline Assembly!");

                        // DEBUG
                        if debug {
                            println!("[Parser::InlineAssembly] string_val: '{}'", self.inline_assembly_ast_node.string_val);
                        }

                        // update the node since it's string_val field has been
                        // extended with inline_assembly code!
                        node_map.insert(self.inline_assembly_ast_node.id, self.inline_assembly_ast_node.clone());

                        // do not forward the token to the parser code
                        return true;
                    }
                }
            }
            RuleElement::Epsilon => {
                // todo!();
            }
            RuleElement::Dot => {
                // todo!();
            }
            RuleElement::AcceptingStateTransition => {
                // todo!();
            }
            RuleElement::Closure => {
                // todo!();
            }
            RuleElement::Unused => {
                // todo!();
            }
            RuleElement::Unknown => {
                // todo!();
            }
        }

        // this is where incoming token are funneled into the inline assembly ast node
        //
        match &self.parser_mode {

            ParserMode::InlineAssembly => {

                // println!("token: {:?}, terminal_value: '{}'", token, terminal_value);

                //
                // Consume Inline Assembly code
                //
                match &token {
                    RuleElement::Terminal(val) => {

                        // println!("inline: '{}'", val);

                        // if val == "WHITESPACE" {
                        //     // ignore whitespace token and only consume newline
                        // } else {
                        //     //println!("[Parser::consume()] terminal: '{:?}', terminal_value: '{}'", token, terminal_value);
                        //     // TODO: add text into node
                        // }
                        if terminal_value == "{" {

                        } else if terminal_value == "}" {

                        } else {
                            // insert the inline assembly code into the inline assembly AST node
                            self.inline_assembly_ast_node.string_val.push_str(terminal_value.clone().as_str());
                        }

                    }
                    _ => {

                    }
                }

                // do not forward the token to the parser code
                return true;
            }
            _ => {
                // exhibit no special behaviour
            }
        }

        // DEBUG
        if debug {
            println!("");
            println!("");
            println!("");
            println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
            println!("[Parser::consume] Step: {}", step);
            println!("[Parser::consume] Stack Before: {:?}", self.stack);
            println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
        }

        // if self.lexer_produce_type_name {
        //     println!("test {:?}", input);
        //     input = RuleElement::Terminal(String::from("TYPE_NAME"));
        //     self.lexer_produce_type_name = false;
        // }

        // peek at the topmost element
        let parse_stack_element = self.stack.pop().unwrap();
        self.stack.push(parse_stack_element.clone());

        // match between RuleElement or StateId
        match &parse_stack_element.element_type {

            ParseStackElementType::RuleElement(rule_element) => {

                // DEBUG
                if debug {
                    println!("[Parser::consume] RuleElement {:?}", rule_element);
                }

                let stack_len = self.stack.len();

                // DEBUG
                if debug {
                    println!("[Parser::consume] stack_len {:?}", stack_len);
                }

                let stack_content = &self.stack[stack_len - 2];

                match &stack_content.element_type {

                    ParseStackElementType::StateId(current_state_id) => {

                        // DEBUG
                        if debug {
                            println!("[Parser::consume] StateId2: {}", current_state_id);
                        }

                        // retrieve parse table row for the newly retrieved state id
                        let parse_table_row = self.parse_table.get(&current_state_id).unwrap();

                        // DEBUG
                        // let contains_key: bool = parse_table_row.contains_key(&rule_element);
                        // println!("State: {}, parse_table_row: {:?}, input: {:?}, contains_key: {:?}",
                        // current_state_id, parse_table_row, input, contains_key);

                        let idk = parse_table_row.get(&rule_element).unwrap();
                        match idk {

                            ParseTableCell::Goto(next_state_id) => {
                                // DEBUG
                                if debug {
                                    println!("[Parser::consume] GOTO: {:?}", *next_state_id);
                                }

                                // PUSH new state id
                                let t3 = ParseStackElementType::<String>::StateId(*next_state_id);
                                let e3 = ParseStackElement {
                                    element_type: t3,
                                    data: String::from(""),
                                    file: file.clone(),
                                    line: line
                                };
                                self.stack.push(e3);
                            }

                            _ => {
                                panic!("[Parser::consume] test");
                            }
                        }
                    }

                    ParseStackElementType::RuleElement(rule_element) => {
                        panic!("[Parser::consume] RuleElement");
                    }
                }

                false
            }

            ParseStackElementType::StateId(current_state_id) => {

                // DEBUG
                if debug {
                    println!("[Parser::consume] StateId3: {}", current_state_id);
                }

                // retrieve the parse table row for the current state
                let parse_table_row = self.parse_table.get(&current_state_id).unwrap();

                // DEBUG
                // if debug {
                //     println!("{:?}", parse_table_row);
                // }

                // DEBUG
                if debug {

                    // state id
                    println!("[Parser::consume] StateId 4: {}", current_state_id);

                    // DEBUG - entire state with indetification and normal rules (Spammy!)
                    // let state = grammar_state_hashmap.get(&current_state_id).unwrap();
                    // println!("[Parser::consume] State: {:?}", state);

                    // parse table row
                    println!("[Parser::consume] parse_table_row: {:?}", parse_table_row);

                    // input symbol
                    println!("[Parser::consume] token/input: {:?}", &token);

                    // check if the parse table is broken or not!
                    let contains_key: bool = parse_table_row.contains_key(&token);
                    println!("[Parser::consume] Contains Key: {:?}", contains_key);
                }

                // // DEBUG
                // println!("*******************************************");
                // for (key, value) in parse_table_row.into_iter() {
                //     println!("{:?} / {:?}", key, value);
                //     println!("{:?}", *key == input);
                // }
                // println!("*******************************************");

                // decide between ACTION (shift / reduce) and GOTO.
                //
                // If the parser row has no cell/row for the input
                // execute GOTO using the stack.
                if !parse_table_row.contains_key(&token) {

                    //
                    // case: execute GOTO
                    //

                    // peek top element
                    let stack_top_element = self.stack.pop().unwrap();
                    self.stack.push(stack_top_element.clone());

                    // DEBUG
                    if debug {
                        println!("stack_top_element: {:?}", stack_top_element);
                    }

                    match &stack_top_element.element_type {

                        ParseStackElementType::StateId(current_state_id) => {

                            // DEBUG - print the type system for debugging
                            if debug {
                                let ts = self.type_system.borrow_mut();
                                println!("[Parser] TYPE SYSTEM ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
                                for (key, value) in ts.clone().into_iter() {
                                    println!("key: {}, \t\tvalue: {}", key, value);
                                }
                                println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
                            }

                            println!("file: {}", file);
                            println!("line: {}", line);

                            // if a StateId is encountered and this match branch is entered,
                            // the input does not comply with the grammar!
                            // The grammar used is: https://www.lysator.liu.se/c/ANSI-C-grammar-y.html
                            // Check the application for syntax errors or update the grammar!
                            panic!("[PANIC] [Parser::consume] StateId: {}", current_state_id);
                        }

                        ParseStackElementType::RuleElement(rule_element) => {
                            // DEBUG
                            if debug {
                                println!("[Parser::consume] RuleElement");
                            }

                            let command = parse_table_row.get(&rule_element).unwrap();
                            match command {

                                ParseTableCell::Goto(state_id) => {
                                    // DEBUG
                                    if debug {
                                        println!("[Parser::consume] GOTO: {:?}", *state_id);
                                    }

                                    // PUSH new state id
                                    // let pse = ParseStackElement::<String>::StateId(*state_id);

                                    let t4 = ParseStackElementType::<String>::StateId(*state_id);
                                    let e4 = ParseStackElement {
                                        element_type: t4,
                                        data: String::from(""),
                                        file: file.clone(),
                                        line: line
                                    };

                                    self.stack.push(e4);

                                    if debug {
                                        println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                        println!("[Parser::consume] Step: {}", step);
                                        println!("[Parser::consume] Stack After: {:?}", self.stack);
                                        println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                    }

                                    false
                                }

                                ParseTableCell::Shift(state_id) => {
                                    // DEBUG
                                    if debug {
                                        println!("[Parser::consume] SHIFT: {:?}", *state_id);
                                    }

                                    // PUSH new state id
                                    // let pse = ParseStackElement::<String>::StateId(*state_id);

                                    let t5 = ParseStackElementType::<String>::StateId(*state_id);
                                    let e5 = ParseStackElement {
                                        element_type: t5,
                                        data: String::from(""),
                                        file: file.clone(),
                                        line: line
                                    };
                                    self.stack.push(e5);

                                    if debug {
                                        println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                        println!("[Parser::consume] Step: {}", step);
                                        println!("[Parser::consume] Stack After: {:?}", self.stack);
                                        println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                    }

                                    false
                                }

                                _ => {
                                    panic!("[Parser::consume] test {:?}", command);
                                }
                            }
                        }
                    }

                } else {

                    //
                    // retrieve the entry from the parse table for the current input
                    // and execute it
                    //

                    let parser_step =
                        parse_table_row.get(&token).expect("Parse table is broken!");
                    match parser_step {

                        ParseTableCell::Shift(next_state_id) => {

                            // DEBUG
                            if debug {
                                println!("[Parser::consume] shift {}", next_state_id);
                            }

                            // push the input symbol
                            let t1 = ParseStackElementType::<String>::RuleElement(token);
                            let e1 = ParseStackElement {
                                element_type: t1,
                                data: terminal_value.clone(),
                                file: file.clone(),
                                line: line
                            };
                            self.stack.push(e1);

                            // push the next state id
                            let t2 = ParseStackElementType::<String>::StateId(*next_state_id);
                            let e2 = ParseStackElement {
                                element_type: t2,
                                data: String::from(""),
                                file: file.clone(),
                                line: line
                            };
                            self.stack.push(e2);

                            // DEBUG
                            if debug {
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                println!("[Parser::consume] Step: {}", step);
                                println!("[Parser::consume] Stack After: {:?}", self.stack);
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                            }

                            // a token has been consumed, return true
                            true
                        }

                        ParseTableCell::Reduce(rule_id) => {

                            //
                            // retrieve and execute the rule by reducing it
                            //

                            let found = rule_map.contains_key(&rule_id);

                            // retrieve rule by id
                            let found_rule = rule_map.get(&rule_id).unwrap();

                            if !found {
                                panic!("[Parser::consume] Rule not found!");
                            } else {
                                // DEBUG
                                if debug {
                                    println!("[Parser::consume] rule: {:?}", found_rule);
                                }

                                // DEBUG
                                if debug {
                                    if self.print_rule_reduction {
                                        print!("[Parser::consume()] REDUCING RULE: ");
                                        found_rule.print_rule_simple();
                                        println!("");
                                    }
                                }

                                //
                                // pop elements from the stack and transfer them into another array for inspection later
                                //

                                // WARNING: The elements are popped in reverse!
                                let mut rule_reverse = Vec::new();
                                for rhs in &found_rule.rhs {

                                    self.stack.pop(); // state id
                                    let temp = self.stack.pop(); // terminal / nonterminal

                                    rule_reverse.push(temp);
                                }

                                //
                                // further take actions based on rule reduced
                                //

                                let callback_rules = true;
                                // let callback_rules = false;
                                if callback_rules {
                                    if debug {
                                        for terminal_rev in rule_reverse.iter().rev() {
                                            print!(", TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                        }
                                        println!("");
                                    }

                                    // println!("[PARSER] [reduce] Rule-Id: {}", found_rule.original_id);

                                    match found_rule.original_id {

                                        // primary_expression -> IDENTIFIER
                                        1 => {

                                            // retrieve the IDENTIIFER token
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {

                                                let rule_element = terminal_rev.clone().unwrap();
                                                value = rule_element.data;

                                                // DEBUGs
                                                // println!("TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // create new node - primary_expression
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("primary_expression")).as_str());

                                            // IDENTIFIER
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            // push new node
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - primary_expression -> IDENTIFIER
                                            //

                                            if self.construct_ast {

                                                let ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut ast_node: AstNode = AstNode::new(ast_node_id);
                                                ast_node.node_type = AstNodeType::Identifier;
                                                ast_node.string_val = value;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node_id);

                                                node_map.insert(ast_node_id, ast_node);
                                            }
                                        }

                                        // primary_expression -> HEX_NUMERIC
                                        2 => {
                                            // put new node on the stack
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                //println!("TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            debug_node_stack.push(debug_node);

                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("primary_expression")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", type_node_id, value.clone()).as_str());

                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            //
                                            // AST - primary_expression -> HEX_NUMERIC
                                            //

                                            if self.construct_ast {

                                                // println!("{:?}", debug_node_id);

                                                // page 252 - every expression needs a type
                                                let data_type_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut data_type_ast_node: AstNode = AstNode::new(data_type_ast_node_id);
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:primary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                // println!("{:?}", value);

                                                let ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut ast_node: AstNode = AstNode::new(ast_node_id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                // https://stackoverflow.com/questions/32381414/converting-a-hexadecimal-string-to-a-decimal-integer
                                                let mut value_with_prefix = value.trim_start_matches("0x");
                                                value_with_prefix = value_with_prefix.trim_end_matches("L");

                                                let res = match u64::from_str_radix(&value_with_prefix, 16) {
                                                    Ok(result) => {
                                                        // println!("Ok");
                                                        // println!("{:?} out{:?}", result, (2u64.pow(32)-1));

                                                        if result > (2u64.pow(32)-1) {
                                                            ast_node.node_type = AstNodeType::ConstULong;
                                                            data_type_ast_node.string_val = String::from("ULong");
                                                            data_type_ast_node.set_analyzed_data_type(DataType::DataTypeUnsignedLong);
                                                            ast_node.string_val = u64::to_string(&result);
                                                        } else {
                                                            ast_node.node_type = AstNodeType::ConstUInt;
                                                            data_type_ast_node.string_val = String::from("UInt");
                                                            data_type_ast_node.set_analyzed_data_type(DataType::DataTypeUnsignedInt);
                                                            ast_node.string_val = u64::to_string(&result);
                                                        }
                                                    }
                                                    Err(e) => {
                                                        panic!("[Parser] Error: {:?}", e);
                                                    }
                                                };

                                                ast_node.data_type = Some(data_type_ast_node.id);

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // primary_expression -> NUMERIC
                                        3 => {
                                            // retrieve value
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("TerminalValue: '{}'", value);
                                            }

                                            // create new node - primary_expression
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("primary_expression")).as_str());

                                            let literal_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let literal_node = DebugNode::new(literal_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", literal_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, literal_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("Rule: {:?}", found_rule.original_id);
                                            // println!("DebugNodeId: {:?}", debug_node_id);

                                            //
                                            // AST - primary_expression -> NUMERIC
                                            //

                                            if self.construct_ast {

                                                // page 252 - every expression needs a type
                                                let data_type_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut data_type_ast_node: AstNode = AstNode::new(data_type_ast_node_id);
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:primary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                // DEBUG
                                                if debug {
                                                    println!("[Parser::consume()] value: {:?}", value);
                                                }

                                                // HEX literals are parsed to unsiged.
                                                // All other literals are parsed to signed.

                                                // The smallest type the parser outputs is signed int (4 byte)
                                                // Short and Char are not used.

                                                // If a literal does not fit into signed int (4 byte)
                                                // it is cast to an 8 byte type. On windows this is long long
                                                // on linux this is long

                                                let mut literal_data_type: DataType = DataType::DataTypeUnknown;

                                                // try signed 4 byte
                                                let result_i32: i32 = match value.parse::<i32>() {
                                                    Ok(val_result) => {
                                                        // literal does fit into signed 4 byte
                                                        literal_data_type = DataType::DataTypeInt;
                                                        val_result
                                                    }
                                                    Err(some_error) => {
                                                        0
                                                    }
                                                };
                                                // if 4 byte did not work, keep trying
                                                if literal_data_type == DataType::DataTypeUnknown {
                                                    // try signed 8 byte
                                                    let result_i64: i64 = match value.parse::<i64>() {
                                                        Ok(val_result) => {
                                                            // literal does fit into signed 8 byte
                                                            literal_data_type = DataType::DataTypeLong;
                                                            val_result
                                                        }
                                                        Err(some_error) => {
                                                            panic!("[Parser::consume()] {}", some_error)
                                                        }
                                                    };
                                                }
                                                // ASSERT! needs a type!
                                                assert_ne!(literal_data_type, DataType::DataTypeUnknown);

                                                let mut ast_node_type: AstNodeType = AstNodeType::Unknown;

                                                match literal_data_type {
                                                    DataType::DataTypeInt => {
                                                        ast_node_type = AstNodeType::ConstInt;

                                                        data_type_ast_node.string_val = String::from("Int");
                                                        data_type_ast_node.set_analyzed_data_type(DataType::from_str("int").unwrap());
                                                    }
                                                    DataType::DataTypeLong => {
                                                        ast_node_type = AstNodeType::ConstLong;

                                                        data_type_ast_node.string_val = String::from("Long");
                                                        data_type_ast_node.set_analyzed_data_type(DataType::from_str("long").unwrap());
                                                    }
                                                    _ => {
                                                        panic!("[Parser] Needs DataType!")
                                                    }
                                                }

                                                /*
                                                let res = match value.parse::<u64>() {

                                                    Ok(result) => {
                                                        // println!("Ok");
                                                        // println!("{:?} {:?}", result, (2u64.pow(32)-1));

                                                        if result > (2u64.pow(32)-1) {
                                                            ast_node.node_type = AstNodeType::ConstULong;
                                                            data_type_ast_node.string_val = String::from("ULong");
                                                            data_type_ast_node.set_analyzed_data_type(DataType::from_str("ulong").unwrap());
                                                        } else {
                                                            ast_node.node_type = AstNodeType::ConstUInt;
                                                            data_type_ast_node.string_val = String::from("UInt");
                                                            data_type_ast_node.set_analyzed_data_type(DataType::from_str("uint").unwrap());
                                                        }
                                                    }

                                                    Err(e) => {
                                                        panic!("[Parser::consume()] The ASTNode needs a type!");
                                                    }
                                                };

                                                // ASSERT! needs a type!
                                                assert_ne!(ast_node.node_type, AstNodeType::Unknown);
                                                */

                                                let ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut ast_node: AstNode = AstNode::new(ast_node_id);
                                                ast_node.node_type = ast_node_type;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;
                                                ast_node.string_val = value;
                                                ast_node.set_analyzed_data_type(data_type_ast_node.get_analyzed_data_type());
                                                ast_node.data_type = Some(data_type_ast_node.id);

                                                // ASSERT! needs a type!
                                                assert_ne!(ast_node.node_type, AstNodeType::Unknown);

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // primary_expression -> FLOAT_NUMERIC
                                        4 => {
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // println!("TerminalValue: '{}'", value);
                                            }

                                            // do not pop from the stack as this is a leaf for a int numeric literal value

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, "primary_expression").as_str());

                                            // push new node to stack

                                            let literal_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let literal_node = DebugNode::new(literal_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", literal_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, literal_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("Rule: {:?}", found_rule.original_id);
                                            // println!("DebugNodeId: {:?}", debug_node_id);

                                            //
                                            // AST - primary_expression -> NUMERIC
                                            //

                                            if self.construct_ast {

                                                // println!("{:?}", value);

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("Double");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::ConstDouble;
                                                ast_node.string_val = value;
                                                ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 5;primary_expression;CHAR_LITERAL
                                        // primary_expression -> CHAR_LITERAL
                                        5 => {
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                            }

                                            // DEBUG
                                            if debug {
                                               println!("[Parser][Rule 5] TerminalValue: '{}'", value);
                                            }

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, value).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - primary_expression -> CHAR_LITERAL
                                            //
                                            // push literal to stack so that it can be retrieved while processing
                                            // parameters to function calls for example (see Rule 10)
                                            //

                                            if self.construct_ast {

                                                let mut literal_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                literal_ast_node.node_type = AstNodeType::ConstChar;
                                                literal_ast_node.string_val = value;

                                                self.ast_stack.push(literal_ast_node.id);

                                                node_map.insert(literal_ast_node.id, literal_ast_node);
                                            }
                                        }

                                        // primary_expression -> STRING_LITERAL
                                        6 => {
                                            let mut value = String::from("");
                                            let mut original_value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                original_value = value.clone();

                                                // DEBUG
                                                // if self.debug {
                                                //    println!("[Parser][Rule 6] TerminalValue: '{}'", value);
                                                // }

                                                // outputting to dot file format causes issues when
                                                // using quotes in dot-labels! Quotes within quotes
                                                // are not allowed! Therefore replace quote occurences
                                                // by single ticks
                                                value = str::replace(&value, "\"", "\'");
                                            }

                                            // println!("TerminalValue: '{}'", value);

                                            // do not pop from the stack as this is a leaf for a int numeric literal value

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("primary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, value).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - primary_expression -> STRING_LITERAL
                                            //
                                            // push literal to stack so that it can be retrieved while processing
                                            // parameters to function calls for example (see Rule 10)
                                            //

                                            if self.construct_ast {

                                                let mut literal_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                literal_ast_node.node_type = AstNodeType::ConstString;
                                                literal_ast_node.string_val = original_value;

                                                self.ast_stack.push(literal_ast_node.id);

                                                node_map.insert(literal_ast_node.id, literal_ast_node);
                                            }
                                        }

                                        // primary_expression -> OPENING_BRACKET expression CLOSING_BRACKET
                                        7 => {
                                            self.node_to_node("primary_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // postfix_expression -> primary_expression
                                        8 => {
                                            self.node_to_node("postfix_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // postfix_expression -> postfix_expression OPENING_ANGULAR_BRACKET expression CLOSING_ANGULAR_BRACKET
                                        9 => {

                                            //
                                            // LHS
                                            //

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("postfix_expression")).as_str());

                                            //
                                            // RHS
                                            //

                                            // take old node from stack - postfix_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // [
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("["));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("[")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ]
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("]"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("]")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression -> postfix_expression OPENING_ANGULAR_BRACKET expression CLOSING_ANGULAR_BRACKET
                                            //

                                            if self.construct_ast {

                                                let index_numeric_ast_node = self.ast_stack_pop().unwrap();

                                                let pointer_ast_node = self.ast_stack_pop().unwrap();

                                                let mut subscript_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                subscript_ast_node.node_type = AstNodeType::Subscript;
                                                subscript_ast_node.lhs = Some(pointer_ast_node);
                                                subscript_ast_node.rhs = Some(index_numeric_ast_node);
                                                subscript_ast_node.file = file.clone();
                                                subscript_ast_node.line = line;

                                                self.ast_stack.push(subscript_ast_node.id);

                                                node_map.insert(subscript_ast_node.id, subscript_ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression OPENING_BRACKET CLOSING_BRACKET
                                        10 => {
                                            self.node_to_node("postfix_expression", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - primary_expression -> IDENTIFIER
                                            //

                                            if self.construct_ast {

                                                // see also rule 10 for function calls with parameters

                                                let primary_ast_node = self.ast_stack_pop().unwrap();

                                                let mut function_call_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_call_ast_node.node_type = AstNodeType::FunctionCall;
                                                function_call_ast_node.string_val = node_map.get(&primary_ast_node).unwrap().string_val.clone();
                                                function_call_ast_node.file = file.clone();
                                                function_call_ast_node.line = line;

                                                let mut exp_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                exp_ast_node.node_type = AstNodeType::Expression;
                                                exp_ast_node.operator_type = AstNodeOperatorType::FunctionCall;
                                                exp_ast_node.lhs = Some(function_call_ast_node.id);
                                                // exp_ast_node.rhs = Some(function_call_ast_node.id);
                                                exp_ast_node.file = file.clone();
                                                exp_ast_node.line = line;

                                                self.ast_stack.push(exp_ast_node.id);

                                                node_map.insert(function_call_ast_node.id, function_call_ast_node);
                                                node_map.insert(exp_ast_node.id, exp_ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression OPENING_BRACKET argument_expression_list CLOSING_BRACKET
                                        11 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("postfix_expression")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression -> postfix_expression OPENING_BRACKET argument_expression_list CLOSING_BRACKET
                                            //

                                            if self.construct_ast {

                                                // see also rule 9 for function calls without parameters

                                                let mut function_call_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_call_ast_node.node_type = AstNodeType::FunctionCall;
                                                function_call_ast_node.file = file.clone();
                                                function_call_ast_node.line = line;

                                                //
                                                // Parameter List
                                                //

                                                while self.parameter_counter > 0 {

                                                    // one parameter is processed
                                                    self.parameter_counter = self.parameter_counter - 1;

                                                    let parameter_ast_node_id = self.ast_stack_pop().unwrap();

                                                    // DEBUG
                                                    if debug {
                                                        println!("[Parser][Rule-11] ast-node-id: {}", parameter_ast_node_id);
                                                    }

                                                    function_call_ast_node.parameters.push(parameter_ast_node_id);
                                                }

                                                // identifier
                                                let identifier_ast_node = self.ast_stack_pop().unwrap();
                                                function_call_ast_node.string_val = node_map.get(&identifier_ast_node).unwrap().string_val.clone();

                                                let mut exp_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                exp_ast_node.node_type = AstNodeType::Expression;
                                                exp_ast_node.operator_type = AstNodeOperatorType::FunctionCall;
                                                exp_ast_node.lhs = Some(function_call_ast_node.id);
                                                exp_ast_node.file = file.clone();
                                                exp_ast_node.line = line;

                                                self.ast_stack.push(exp_ast_node.id);

                                                node_map.insert(function_call_ast_node.id, function_call_ast_node);
                                                node_map.insert(exp_ast_node.id, exp_ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression DOT IDENTIFIER
                                        12 => {

                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("postfix_expression")).as_str());

                                            // take old node from stack - postfix_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // .
                                            // create new node id
                                            // create new node with node id and label
                                            let inc_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let inc_node = DebugNode::new(inc_node_id, String::from("."));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", inc_node_id, inc_node_id, String::from(".")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, inc_node.id).as_str());

                                            // IDENTIFIER
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression DOT IDENTIFIER
                                            //

                                            if self.construct_ast {

                                                // example: person
                                                let struct_identifier_ast_node = self.ast_stack_pop().unwrap();

                                                // // page 496 - Dot(exp structure, identifier member)
                                                // let mut dot_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                // dot_ast_node.node_type = AstNodeType::Dot;
                                                // // data_type_ast_node.string_val = String::from("undefined_type:unary_expression");

                                                // // operator
                                                // let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                // operator_ast_node.node_type = AstNodeType::Operator;
                                                // operator_ast_node.operator_type = AstNodeOperatorType::Increment;

                                                // field - e.g. age of struct person
                                                let member_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut member_ast_node: AstNode = AstNode::new(member_ast_node_id);
                                                member_ast_node.node_type = AstNodeType::Identifier;
                                                member_ast_node.operator_type = AstNodeOperatorType::Dot;
                                                member_ast_node.string_val = value.clone();
                                                member_ast_node.file = file.clone();
                                                member_ast_node.line = line;

                                                let ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut ast_node: AstNode = AstNode::new(ast_node_id);
                                                ast_node.node_type = AstNodeType::Dot;
                                                ast_node.operator_type = AstNodeOperatorType::Dot;
                                                ast_node.lhs = Some(struct_identifier_ast_node); // structure
                                                ast_node.rhs = Some(member_ast_node.id); // structure-field / member
                                                // ast_node.data_type = Some(Box::new(data_type_ast_node));
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(member_ast_node.id, member_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression PTR_OP IDENTIFIER
                                        //
                                        // e.g. head_p->data
                                        13 => {

                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // println!("TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // println!("value: {}", value);

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));

                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", debug_node_id, debug_node_id, String::from("postfix_expression")).as_str());

                                            // postfix_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // PTR_OP
                                            // create new node id
                                            // create new node with node id and label
                                            let ptr_op_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let ptr_op_node = DebugNode::new(ptr_op_node_id, String::from("PTR_OP"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", ptr_op_node_id, String::from("PTR_OP")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, ptr_op_node.id).as_str());

                                            // // IDENTIFIER - take old node from stack
                                            // let identifier_node = debug_node_stack.pop().unwrap();
                                            // // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            // string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            // IDENTIFIER
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            // // push new node
                                            // debug_node_stack.push(identifier_node);

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression DOT IDENTIFIER
                                            //

                                            if self.construct_ast {

                                                // example: person
                                                let struct_identifier_ast_node = self.ast_stack_pop().unwrap();

                                                // // page 496 - Dot(exp structure, identifier member)
                                                // let mut dot_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                // dot_ast_node.node_type = AstNodeType::Dot;
                                                // // data_type_ast_node.string_val = String::from("undefined_type:unary_expression");

                                                // // operator
                                                // let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                // operator_ast_node.node_type = AstNodeType::Operator;
                                                // operator_ast_node.operator_type = AstNodeOperatorType::Increment;

                                                // field - e.g. age of struct person
                                                let mut member_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                member_ast_node.node_type = AstNodeType::Identifier;
                                                member_ast_node.operator_type = AstNodeOperatorType::Arrow;
                                                member_ast_node.string_val = value.clone();
                                                member_ast_node.file = file.clone();
                                                member_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Arrow;
                                                ast_node.operator_type = AstNodeOperatorType::Arrow;
                                                ast_node.lhs = Some(struct_identifier_ast_node); // structure
                                                ast_node.rhs = Some(member_ast_node.id); // structure-field / member
                                                // ast_node.data_type = Some(Box::new(data_type_ast_node));
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(member_ast_node.id, member_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression INC_OP
                                        // example code: i++;
                                        14 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("postfix_expression")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();

                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ++
                                            // create new node id
                                            // create new node with node id and label
                                            let inc_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let inc_node = DebugNode::new(inc_node_id, String::from("++"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", inc_node_id, inc_node_id, String::from("++")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, inc_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression -> postfix_expression INC_OP
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:unary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                // operator
                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Increment;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                //let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                //ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = AstNodeOperatorType::Increment;
                                                //ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // source
                                                //ast_node.rhs = Some(expression_ast_node_id); // target
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                //ast_node.file = file.clone();
                                                //ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = node_map.get(&operator_ast_node.id).unwrap().operator_type.clone();
                                                ast_node.operator_type = AstNodeOperatorType::Increment;
                                                ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node); // dst
                                                //ast_node.rhs = Some(expression_ast_node); // src
                                                // LHS - operation to perform
                                                ast_node.lhs = Some(operator_ast_node.id);
                                                // RHS - operand to perform the operation on
                                                ast_node.rhs = Some(expression_ast_node_id);
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // postfix_expression -> postfix_expression DEC_OP
                                        15 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("postfix_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("postfix_expression")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // --
                                            // create new node id
                                            // create new node with node id and label
                                            let inc_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let inc_node = DebugNode::new(inc_node_id, String::from("--"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", inc_node_id, String::from("--")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, inc_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - postfix_expression -> postfix_expression DEC_OP
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:postfix_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                // operator
                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Decrement;

                                                //let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                //ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = AstNodeOperatorType::Decrement;
                                                //ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // source
                                                //ast_node.rhs = Some(expression_ast_node_id); // target
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                //ast_node.file = file.clone();
                                                //ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = node_map.get(&operator_ast_node.id).unwrap().operator_type.clone();
                                                ast_node.operator_type = AstNodeOperatorType::Decrement;
                                                ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node); // dst
                                                //ast_node.rhs = Some(expression_ast_node); // src
                                                // LHS - operation to perform
                                                ast_node.lhs = Some(operator_ast_node.id);
                                                // RHS - operand to perform the operation on
                                                ast_node.rhs = Some(expression_ast_node_id);
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // argument_expression_list -> assignment_expression
                                        16 => {
                                            self.node_to_node("argument_expression_list", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - argument_expression_list -> assignment_expression
                                            //

                                            if self.construct_ast {
                                                self.parameter_counter = self.parameter_counter + 1;
                                            }
                                        }

                                        // argument_expression_list -> argument_expression_list COMMA assignment_expression
                                        17 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("argument_expression_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("argument_expression_list")).as_str());

                                            // ,
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(","));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from(",")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - argument_expression_list -> argument_expression_list COMMA assignment_expression
                                            //

                                            if self.construct_ast {
                                                self.parameter_counter = self.parameter_counter + 1;
                                            }
                                        }

                                        // unary_expression -> postfix_expression
                                        18 => {
                                            self.node_to_node("unary_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // unary_expression -> INC_OP unary_expression
                                        // example: ++i;
                                        // SideNode: i++; is covered by Rule 13!
                                        19 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_expression")).as_str());

                                            // INC_OP
                                            // create new node id
                                            // create new node with node id and label
                                            let operator_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let operator_node = DebugNode::new(operator_node_id, String::from("INC_OP"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", operator_node_id, String::from("INC_OP")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, operator_node.id).as_str());

                                            // take old node from stack - unary_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_expression -> INC_OP unary_expression
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::PrefixOperator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::PrefixIncrement;
                                                operator_ast_node.string_val = String::from("++");
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:unary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                //let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                //ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = AstNodeOperatorType::Increment;
                                                //ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // source
                                                //ast_node.rhs = Some(expression_ast_node_id); // target
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                //ast_node.file = file.clone();
                                                //ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = node_map.get(&operator_ast_node.id).unwrap().operator_type.clone();
                                                ast_node.operator_type = AstNodeOperatorType::Increment;
                                                ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // dst
                                                //ast_node.rhs = Some(expression_ast_node_id); // src
                                                // LHS - operation to perform
                                                ast_node.lhs = Some(operator_ast_node.id);
                                                // RHS - operand to perform the operation on
                                                ast_node.rhs = Some(expression_ast_node_id);
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_expression -> DEC_OP unary_expression
                                        20 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_expression")).as_str());

                                            // INC_OP
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("DEC_OP"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("DEC_OP")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // take old node from stack - unary_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_expression -> INC_OP unary_expression
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::PrefixOperator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::PrefixDecrement;
                                                operator_ast_node.string_val = String::from("--");
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:unary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                //let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                //ast_node.node_type = AstNodeType::Unary;
                                                //ast_node.operator_type = AstNodeOperatorType::Decrement;
                                                //ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(operator_ast_node.id); // operator
                                                //ast_node.rhs = Some(expression_ast_node); // operand
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                //ast_node.file = file.clone();
                                                //ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Unary;
                                                ast_node.operator_type = node_map.get(&operator_ast_node.id).unwrap().operator_type.clone();
                                                ast_node.operator = Some(operator_ast_node.id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // dst
                                                //ast_node.rhs = Some(expression_ast_node_id); // src
                                                // LHS - operation to perform
                                                ast_node.lhs = Some(operator_ast_node.id);
                                                // RHS - operand to perform the operation on
                                                ast_node.rhs = Some(expression_ast_node_id);
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_expression -> unary_operator cast_expression
                                        // example !var_1
                                        21 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_expression")).as_str());

                                            // RHS (value that the operator is applied to) - take old node from stack
                                            let rhs_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("{:?}", rhs_debug_node);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, rhs_debug_node.id).as_str());

                                            // unary operator - take old node from stack
                                            let unary_operator_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("{:?}", unary_operator_debug_node);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, unary_operator_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_expression -> unary_operator cast_expression
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();
                                                let data_type = node_map.get(&expression_ast_node_id).unwrap().get_analyzed_data_type();
                                                // println!("{:?}", expression_ast_node_id);
                                                let operator_ast_node_id = self.ast_stack_pop().unwrap();
                                                // println!("{:?}", operator_ast_node);

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:unary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Unary;
                                                ast_node.operator_type = node_map.get(&operator_ast_node_id).unwrap().operator_type.clone();
                                                ast_node.operator = Some(operator_ast_node_id); // operator
                                                //ast_node.lhs = Some(expression_ast_node_id); // dst
                                                //ast_node.rhs = Some(expression_ast_node_id); // src
                                                // LHS - operation to perform
                                                ast_node.lhs = Some(operator_ast_node_id);
                                                // RHS - operand to perform the operation on
                                                ast_node.rhs = Some(expression_ast_node_id);
                                                //ast_node.data_type = Some(data_type_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                // Nora Sandler, page 254, as a type take the type of the inner node
                                                ast_node.set_analyzed_data_type(data_type);

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_expression -> SIZEOF unary_expression
                                        22 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_operator")).as_str());

                                            // SIZEOF
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("SIZEOF"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("SIZEOF")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // take old node from stack - type_name
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - unary_expression -> SIZEOF unary_expression
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node = self.ast_stack_pop().unwrap();

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::SizeOf;
                                                ast_node.expression = Some(expression_ast_node);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_expression -> SIZEOF OPENING_BRACKET type_name CLOSING_BRACKET
                                        23 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_operator")).as_str());

                                            // SIZEOF
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("SIZEOF"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("SIZEOF")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // OPENING_BRACKET
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("OPENING_BRACKET"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("OPENING_BRACKET")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack - type_name
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // CLOSING_BRACKET
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("CLOSING_BRACKET"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("CLOSING_BRACKET")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_expression -> SIZEOF OPENING_BRACKET type_name CLOSING_BRACKET
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::SizeOf;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_operator -> AMPERSAND
                                        24 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("unary_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("unary_operator")).as_str());

                                            // AMPERSAND
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("&"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("&")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_operator -> AMPERSAND
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::AddrOf;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_operator -> ASTERISK
                                        25 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, String::from("unary_operator"), found_rule.original_id));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{}\"]\n", debug_node_id, String::from("unary_operator"), found_rule.original_id).as_str());

                                            // ASTERISK
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("*"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("*")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_operator -> ASTERISK
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::Dereference;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 26;unary_operator;PLUS
                                        26 => {
                                            todo!()
                                        }

                                        // unary_operator -> MINUS
                                        27 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, String::from("unary_operator"), found_rule.original_id));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("unary_operator")).as_str());

                                            // MINUS
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("-"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("-")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_operator -> MINUS
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::Negate;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_operator -> TILDE
                                        28 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, String::from("unary_operator"), found_rule.original_id));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("unary_operator")).as_str());

                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("~"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("~")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_operator -> TILDE
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::Complement;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;
                                                // Nora Sandler, page 254, Not operator ends up being a int datatype
                                                // all other operators use the data type of the inner node
                                                // ast_node.analyzed_data_type = DataType::from_str("int").unwrap();

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // unary_operator -> EXCLAMATION_MARK
                                        29 => {

                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, String::from("unary_operator"), found_rule.original_id));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("unary_operator")).as_str());

                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("!"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("!")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - unary_operator -> EXCLAMATION_MARK
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Operator;
                                                ast_node.operator_type = AstNodeOperatorType::Not;
                                                // Nora Sandler, page 254, Not operator ends up being a int datatype
                                                // all other operators use the data type of the inner node
                                                ast_node.set_analyzed_data_type(DataType::from_str("int").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // cast_expression -> OPENING_BRACKET type_name CLOSING_BRACKET cast_expression
                                        30 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("cast_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            // string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, String::from("cast_expression")).as_str());
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("cast_expression")).as_str());

                                            // OPENING_BRACKET
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("(")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // type_name - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // CLOSING_BRACKET
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from(")"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from(")")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // cast_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - cast_expression -> OPENING_BRACKET type_name CLOSING_BRACKET cast_expression
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node = self.ast_stack_pop().unwrap();
                                                let type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let type_ast_node = node_map.get(&type_ast_node_id).unwrap();

                                                // page 252 - every expression needs a type
                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::DataType;
                                                data_type_ast_node.string_val = String::from("undefined_type:primary_expression");
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                let mut cast_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                cast_ast_node.node_type = AstNodeType::Expression;
                                                cast_ast_node.operator_type = AstNodeOperatorType::Cast;

                                                let type_name = type_ast_node.string_val.clone();

                                                let ts = self.type_system.borrow_mut();
                                                let found_data_type: DataType = ts.get(&type_name).unwrap().clone();
                                                // println!("[Parser] found_data_type: {:?}", found_data_type);

                                                //cast_ast_node.set_analyzed_data_type(DataType::from_str(&type_name).unwrap());
                                                cast_ast_node.set_analyzed_data_type(found_data_type);

                                                cast_ast_node.lhs = Some(type_ast_node_id);
                                                cast_ast_node.rhs = Some(expression_ast_node);
                                                cast_ast_node.data_type = Some(data_type_ast_node.id);
                                                cast_ast_node.file = file.clone();
                                                cast_ast_node.line = line;

                                                self.ast_stack.push(cast_ast_node.id);

                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                node_map.insert(cast_ast_node.id, cast_ast_node);
                                            }
                                        }

                                        // cast_expression -> unary_expression
                                        31 => {
                                            self.node_to_node("cast_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // multiplicative_expression -> cast_expression ASTERISK multiplicative_expression
                                        32 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("additive_expression"));

                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("additive_expression")).as_str());

                                            // take old node from stack - multiplicative_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // MUL
                                            // create new node id
                                            // create new node with node id and label
                                            let mul_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let mus_node = DebugNode::new(mul_node_id, String::from("MUL"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", mul_node_id, String::from("MUL")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, mus_node.id).as_str());

                                            // take old node from stack - cast_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - multiplicative_expression -> cast_expression ASTERISK multiplicative_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Multiplication;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Multiplication;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // multiplicative_expression -> cast_expression SLASH multiplicative_expression
                                        33 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("multiplicative_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("multiplicative_expression")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // /
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("/"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("/")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - multiplicative_expression -> cast_expression SLASH multiplicative_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Division;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Division;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // multiplicative_expression -> cast_expression PERCENT multiplicative_expression
                                        34 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("multiplicative_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("multiplicative_expression")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // %
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("%"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("%")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - multiplicative_expression -> cast_expression SLASH multiplicative_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Remainder;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Remainder;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // multiplicative_expression -> cast_expression
                                        35 => {
                                            self.node_to_node("multiplicative_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // additive_expression -> multiplicative_expression PLUS additive_expression
                                        36 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("additive_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("additive_expression")).as_str());

                                            // take old node from stack - multiplicative_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // PLUS
                                            // create new node id
                                            // create new node with node id and label
                                            let plus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let plus_node = DebugNode::new(plus_node_id, String::from("PLUS"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", plus_node_id, String::from("PLUS")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, plus_node.id).as_str());

                                            // take old node from stack - additive_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - additive_expression -> multiplicative_expression PLUS additive_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Addition;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Addition;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // additive_expression -> multiplicative_expression MINUS additive_expression
                                        37 => {

                                            // additive_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("additive_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("additive_expression")).as_str());

                                            // take old node from stack - multiplicative_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // MINUS
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("MINUS"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("MINUS")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - additive_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - additive_expression -> multiplicative_expression MINUS additive_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Subtraction;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Subtraction;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // additive_expression -> multiplicative_expression
                                        38 => {
                                            self.node_to_node("additive_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // shift_expression -> additive_expression LEFT_OP shift_expression
                                        39 => {
                                            // shift_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("shift_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("shift_expression")).as_str());

                                            // take old node from stack - additive_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // LEFT_OP
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("LEFT_SHIFT <<"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("LEFT_SHIFT <<")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - shift_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - shift_expression -> additive_expression LEFT_OP shift_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::LeftShift;
                                                operator_ast_node.string_val = String::from("<<");
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                // println!("operator_ast_node: {:?}", operator_ast_node);

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::LeftShift;
                                                ast_node.string_val = String::from("<<");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // shift_expression -> additive_expression RIGHT_OP shift_expression
                                        40 => {
                                            // shift_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("shift_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("shift_expression")).as_str());

                                            // take old node from stack - additive_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // RIGHT_OP
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("RIGHT_SHIFT >>"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("RIGHT_SHIFT >>")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - shift_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - shift_expression -> additive_expression RIGHT_OP shift_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::RightShift;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::RightShift;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // shift_expression -> additive_expression
                                        41 => {
                                            self.node_to_node("shift_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // relational_expression -> shift_expression LT relational_expression
                                        42 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("relational_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("relational_expressions")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // <
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("<"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("<")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression LT relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::LessThan;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::LessThan;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // relational_expression -> shift_expression GT relational_expression
                                        43 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("relational_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("relational_expressions")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // <
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(">"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from(">")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression GT relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::GreaterThan;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::GreaterThan;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // relational_expression -> shift_expression LE_OP relational_expression
                                        44 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("relational_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("relational_expressions")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // <=
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("<="));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("<=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression LE_OP relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::LessThanOrEqual;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::LessThanOrEqual;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // relational_expression -> shift_expression GE_OP relational_expression
                                        45 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("relational_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("relational_expressions")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // <=
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(">="));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from(">=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression LE_OP relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::GreaterThanOrEqual;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::GreaterThanOrEqual;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // relational_expression -> shift_expression
                                        46 => {
                                            self.node_to_node("relational_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // equality_expression -> relational_expression EQ_OP equality_expression
                                        47 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("equality_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("equality_expression")).as_str());

                                            // relational_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ==
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("=="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("==")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // equality_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression EQ_OP relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Equal;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Equal;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // equality_expression -> relational_expression NE_OP equality_expression
                                        48 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("equality_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("equality_expression")).as_str());

                                            // relational_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // !=
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("!="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("!=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // equality_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - relational_expression -> shift_expression NE_OP relational_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::NotEqual;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::NotEqual;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // equality_expression -> relational_expression
                                        49 => {
                                            self.node_to_node("equality_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // and_expression -> equality_expression AMPERSAND and_expression
                                        50 => {
                                            // and_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("and_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("and_expression")).as_str());

                                            // take old node from stack - equality_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // AMPERSAND
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("AND &"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("AND &")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - and_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - and_expression -> equality_expression AMPERSAND and_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::And;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::And;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // and_expression -> equality_expression
                                        51 => {
                                            self.node_to_node("and_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // exclusive_or_expression -> and_expression CIRCUMFLEX exclusive_or_expression
                                        52 => {
                                            // exclusive_or_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("inclusive_or_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("inclusive_or_expression")).as_str());

                                            // take old node from stack - and_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // CIRCUMFLEX
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("XOR ^"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("XOR ^")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - exclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - and_expression -> equality_expression AMPERSAND and_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Xor;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Xor;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // exclusive_or_expression -> and_expression
                                        53 => {
                                            self.node_to_node("exclusive_or_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // inclusive_or_expression -> exclusive_or_expression OR inclusive_or_expression
                                        54 => {
                                            // inclusive_or_expression
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("inclusive_or_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("inclusive_or_expression")).as_str());

                                            // take old node from stack - exclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // BAR
                                            // create new node id
                                            // create new node with node id and label
                                            let minus_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let minus_node = DebugNode::new(minus_node_id, String::from("OR |"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", minus_node_id, String::from("OR |")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, minus_node.id).as_str());

                                            // take old node from stack - inclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - and_expression -> equality_expression AMPERSAND and_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::Or;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::Or;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // inclusive_or_expression -> exclusive_or_expression
                                        55 => {
                                            self.node_to_node("inclusive_or_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // logical_and_expression -> inclusive_or_expression AND_OP logical_and_expression
                                        56 => {
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("logical_and_expression"));
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("logical_and_expression")).as_str());

                                            // take old node from stack - exclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // logical_and_expression - 2x AMPERSAND
                                            // create new node id
                                            // create new node with node id and label
                                            let logical_and_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let logical_and_node = DebugNode::new(logical_and_node_id, String::from("AND &&"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", logical_and_node_id, String::from("AND &&")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, logical_and_node.id).as_str());

                                            // take old node from stack - inclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, logical_and_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - and_expression -> equality_expression AMPERSAND and_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::LogicalAnd;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::LogicalAnd;
                                                ast_node.set_analyzed_data_type(DataType::from_str("int").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // logical_and_expression -> inclusive_or_expression
                                        57 => {
                                            self.node_to_node("logical_and_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // logical_or_expression -> logical_and_expression OR_OP logical_or_expression
                                        58 => {
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("logical_or_expression"));
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("logical_or_expression")).as_str());

                                            // take old node from stack - exclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // logical_or_expression - 2x |
                                            // create new node id
                                            // create new node with node id and label
                                            let logical_or_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let logical_or_node = DebugNode::new(logical_or_node_id, String::from("LOGICAL_OR ||"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", logical_or_node_id, String::from("LOGICAL_OR ||")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, logical_or_node.id).as_str());

                                            // take old node from stack - inclusive_or_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, logical_or_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - and_expression -> equality_expression AMPERSAND and_expression
                                            //

                                            if self.construct_ast {

                                                let rhs_ast_node = self.ast_stack_pop().unwrap();
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                let mut operator_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                operator_ast_node.node_type = AstNodeType::Operator;
                                                operator_ast_node.operator_type = AstNodeOperatorType::LogicalOr;
                                                operator_ast_node.file = file.clone();
                                                operator_ast_node.line = line;

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Binary;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator = Some(operator_ast_node.id);
                                                ast_node.operator_type = AstNodeOperatorType::LogicalOr;
                                                ast_node.set_analyzed_data_type(DataType::from_str("int").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(operator_ast_node.id, operator_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // logical_or_expression -> logical_and_expression
                                        59 => {
                                            self.node_to_node("logical_or_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // conditional_expression -> logical_or_expression QUESTION_MARK expression COLON conditional_expression
                                        60 => {

                                            // new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("conditional_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("conditional_expression")).as_str());

                                            // logical_or_expression - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ?
                                            // create new node id
                                            // create new node with node id and label
                                            let operator_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let operator_node = DebugNode::new(operator_node_id, String::from("?"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", operator_node_id, operator_node_id, String::from("?")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, operator_node.id).as_str());

                                            // true_expression - take old node from stack
                                            let true_expression_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, true_expression_node.id).as_str());

                                            // :
                                            // create new node id
                                            // create new node with node id and label
                                            let colon_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let colon_node = DebugNode::new(colon_node_id, String::from(":"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", colon_node_id, colon_node_id, String::from(":")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, colon_node.id).as_str());

                                            // false_expression - take old node from stack
                                            let false_expression = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, false_expression.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - conditional_expression -> logical_or_expression QUESTION_MARK expression COLON conditional_expression
                                            //

                                            if self.construct_ast {

                                                let first_ast_node = self.ast_stack_pop().unwrap(); // false-statement
                                                let second_ast_node = self.ast_stack_pop().unwrap(); // true-statement
                                                let third_ast_node = self.ast_stack_pop().unwrap(); // expression-statement

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Conditional;
                                                ast_node.lhs = Some(second_ast_node); // true-statement
                                                ast_node.rhs = Some(first_ast_node); // false-statement
                                                ast_node.expression = Some(third_ast_node); // expression-statement
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // conditional_expression -> logical_or_expression
                                        61 => {
                                            self.node_to_node("conditional_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // assignment_expression -> unary_expression assignment_operator assignment_expression
                                        62 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_expression"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_expression")).as_str());

                                            // take old node from stack - unary_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - assignment_operator
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - assignment_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_expression -> unary_expression assignment_operator assignment_expression
                                            //

                                            if self.construct_ast {

                                                // source value element (variable or expression or literal)
                                                let rhs_ast_node = self.ast_stack_pop().unwrap();

                                                // operator (= equals token for assignment operator)
                                                let operator_ast_node_id = self.ast_stack_pop().unwrap();
                                                let operator_ast_node = node_map.get(&operator_ast_node_id).unwrap();

                                                // dest value element
                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                // create new expression AST Node
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Expression;
                                                ast_node.lhs = Some(lhs_ast_node);
                                                ast_node.rhs = Some(rhs_ast_node);
                                                ast_node.operator_type = operator_ast_node.operator_type.clone();
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                // DEBUG
                                                if debug {
                                                    println!("{:?}", ast_node);
                                                }

                                                assert!(ast_node.lhs.is_some());
                                                assert!(ast_node.rhs.is_some());

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_expression -> conditional_expression
                                        63 => {
                                            self.node_to_node("assignment_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // assignment_operator -> EQUALS_SIGN
                                        64 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // =
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> EQUALS_SIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::Assignment;
                                                ast_node.string_val = String::from("=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> MUL_ASSIGN
                                        65 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // =
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("*="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("*=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> MUL_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::MulAssignment;
                                                ast_node.string_val = String::from("*=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> DIV_ASSIGN
                                        66 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // =
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("/="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("/=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> DIV_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::DivAssignment;
                                                ast_node.string_val = String::from("/=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> MOD_ASSIGN
                                        67 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // =
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("%="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("%=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> MOD_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::ModAssignment;
                                                ast_node.string_val = String::from("%=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> ADD_ASSIGN
                                        68 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("+="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("+=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> ADD_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::AddAssignment;
                                                ast_node.string_val = String::from("+=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> SUB_ASSIGN
                                        69 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("-="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("-=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> SUB_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::SubAssignment;
                                                ast_node.string_val = String::from("-=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> LEFT_ASSIGN
                                        70 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("<<="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("<<=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> LEFT_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::LeftShiftAssignment;
                                                ast_node.string_val = String::from("<<=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> RIGHT_ASSIGN
                                        71 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from(">>="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from(">>=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> RIGHT_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::RightShiftAssignment;
                                                ast_node.string_val = String::from(">>=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> AND_ASSIGN
                                        72 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("&="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("&=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> AND_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::BinaryAndAssignment;
                                                ast_node.string_val = String::from("&=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> XOR_ASSIGN
                                        73 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("^="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("^=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> XOR_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::BinaryXorAssignment;
                                                ast_node.string_val = String::from("|=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // assignment_operator -> OR_ASSIGN
                                        74 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("assignment_operator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("assignment_operator")).as_str());

                                            // +=
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("|="));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from("|=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - assignment_operator -> OR_ASSIGN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::AssignmentOperator;
                                                ast_node.operator_type = AstNodeOperatorType::BinaryOrAssignment;
                                                ast_node.string_val = String::from("|=");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // expression -> assignment_expression
                                        // 75;expression;assignment_expression
                                        75 => {
                                            self.node_to_node("expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 76;expression;expression;COMMA;assignment_expression
                                        76 => {
                                            todo!();
                                        }

                                        // constant_expression -> conditional_expression
                                        77 => {
                                            self.node_to_node("constant_expression", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // declaration -> declaration_specifiers init_declarator_list SEMICOLON
                                        78 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration")).as_str());

                                            // take old node from stack - declaration_specifiers
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("Label: {}", old_debug_node.label);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - init_declarator_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("Label: {}", old_debug_node.label);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // SEMICOLON (;)
                                            // create new node id
                                            // create new node with node id and label
                                            let semicolon_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let semicolon_node = DebugNode::new(semicolon_node_id, String::from(";"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", semicolon_node_id, String::from(";")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, semicolon_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING
                                            //

                                            if self.typedef_found {

                                                // reset
                                                self.set_typedef_active(false);
                                                self.typedef_found = false;
                                                self.last_type_specifier = String::new();
                                                self.last_source_type = String::new();

                                                //
                                                // AST - [77] - declaration -> declaration_specifiers init_declarator_list SEMICOLON
                                                //

                                                if self.construct_ast {

                                                    // DEBUG
                                                    // self.print_ast_stack(node_map);

                                                    // take the new-type identifier from the ast stack
                                                    let new_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let new_type_ast_node = node_map.get(&new_type_ast_node_id).unwrap().clone();
                                                    //println!("new_type_ast_node: '{}'", &new_type_ast_node.string_val);

                                                    // take the type node from the ast stack
                                                    let old_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let old_type_ast_node = node_map.get(&old_type_ast_node_id).unwrap().clone();
                                                    //println!("old_type_ast_node: '{}'", &old_type_ast_node.string_val);

                                                    // take the qualifier (signed / unsigned) node from the ast stack
                                                    let temp_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let temp_ast_node = node_map.get(&temp_ast_node_id).unwrap().clone();
                                                    //println!("qualifier: '{}'", &temp_ast_node.string_val);

                                                    let mut old_type = String::new();
                                                    if temp_ast_node.string_val == "TYPEDEF" {
                                                        old_type = old_type_ast_node.string_val.clone();
                                                    } else {
                                                        old_type.push_str(temp_ast_node.string_val.clone().as_str());
                                                        old_type.push_str(" ");
                                                        old_type.push_str(old_type_ast_node.string_val.clone().as_str());

                                                        // take the TYPEDEF node from the AST stack
                                                        let typedef_ast_node_id = self.ast_stack_pop().unwrap();
                                                        let typedef_ast_node = node_map.get(&typedef_ast_node_id).unwrap().clone();
                                                        // println!("'{}'", &typedef_ast_node.string_val);

                                                        // DEBUG
                                                        // self.print_ast_stack(node_map);
                                                    }

                                                    //
                                                    // TYPE-SYSTEM
                                                    //

                                                    let old_type_name = old_type.clone();
                                                    let new_type_name = new_type_ast_node.string_val.clone();

                                                    // DEBUG
                                                    if debug {
                                                        if LOWER_CASE_TYPES {
                                                            println!("[TYPE-SYSTEM-1] Typedeffing: '{}' -> '{}'", old_type_name.to_lowercase(), new_type_name);
                                                        } else {
                                                            println!("[TYPE-SYSTEM-1] Typedeffing: '{}' -> '{}'", old_type_name, new_type_name);
                                                        }
                                                    }

                                                    // handle type system here

                                                    {
                                                        let old_type_temp: String;
                                                        let new_type_temp: String;

                                                        if LOWER_CASE_TYPES {
                                                            old_type_temp = old_type_name.clone().to_lowercase();
                                                            new_type_temp = new_type_name.clone().to_lowercase();
                                                        } else {
                                                            old_type_temp = old_type_name.clone();
                                                            new_type_temp = new_type_name.clone();
                                                        }

                                                        let mut ts = self.type_system.borrow_mut();
                                                        let old_data_type: DataType = ts.get(&old_type_temp).unwrap().clone();

                                                        ts.insert(new_type_temp, old_data_type);
                                                    }

                                                    // insert the typedef back into the AST

                                                    let mut old_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    old_type_ast_node.node_type = AstNodeType::Identifier;
                                                    old_type_ast_node.string_val = String::from(old_type_name);
                                                    old_type_ast_node.file = file.clone();
                                                    old_type_ast_node.line = line;

                                                    let mut new_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    new_type_ast_node.node_type = AstNodeType::Identifier;
                                                    new_type_ast_node.string_val = String::from(new_type_name);
                                                    new_type_ast_node.file = file.clone();
                                                    new_type_ast_node.line = line;

                                                    let mut typedef_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    typedef_ast_node.node_type = AstNodeType::Typedef;
                                                    typedef_ast_node.string_val = String::from("TYPEDEF");
                                                    typedef_ast_node.lhs = Some(old_type_ast_node.id.clone());
                                                    typedef_ast_node.rhs = Some(new_type_ast_node.id.clone());
                                                    typedef_ast_node.file = file.clone();
                                                    typedef_ast_node.line = line;

                                                    // Why push the typedef back to the AST stack???????????
                                                    // self.ast_stack.push(typedef_ast_node.id);

                                                    node_map.insert(typedef_ast_node.id, typedef_ast_node);
                                                    node_map.insert(new_type_ast_node.id, new_type_ast_node);
                                                    node_map.insert(old_type_ast_node.id, old_type_ast_node);
                                                }

                                            } else {

                                                //
                                                // AST - [77] - declaration -> declaration_specifiers init_declarator_list SEMICOLON
                                                // e.g. int a;
                                                // e.g. int a = 0;
                                                //

                                                if self.construct_ast {

                                                    // DEBUG
                                                    if debug {
                                                        println!("[Parser]: ");
                                                        self.print_ast_stack(node_map);
                                                    }

                                                    //
                                                    // Can be a variable or function.
                                                    //
                                                    // example: int a = 1;
                                                    // example: int foo(int a);
                                                    // example: point_t p0;
                                                    //

                                                    // Format:
                                                    // 1st pop: declarator (function declaration)
                                                    // 2nd pop: data type of function return or variable
                                                    // 3rd pop: initializer SingleInit or CompoundInit

                                                    let mut inline_assembly_ast_node_ids = Vec::<usize>::new();
                                                    let mut inline_assembly_ast_node_found: bool = false;

                                                    loop {

                                                        let node_id = self.ast_stack_peek();

                                                        let node = node_map.get(&node_id).unwrap();
                                                        if node.node_type == AstNodeType::InlineAssembly {
                                                            let inline_assembly_ast_node_id = self.ast_stack_pop().unwrap();
                                                            inline_assembly_ast_node_ids.push(inline_assembly_ast_node_id);
                                                            inline_assembly_ast_node_found = true;
                                                        } else {
                                                            break;
                                                        }

                                                    }

                                                    // DEBUG
                                                    // self.print_ast_stack(node_map);

                                                    let declarator_ast_node_id = self.ast_stack_pop().unwrap(); // name/identifier and optional initialization value
                                                    let declarator_ast_node = node_map.get(&declarator_ast_node_id).unwrap();
                                                    //println!("declarator_ast_node:\n{:?}", declarator_ast_node);

                                                    let data_type_ast_node_id = self.ast_stack_pop().unwrap(); // (return value) data type
                                                    let data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap();
                                                    // println!("data_type_ast_node:\n{:?}", data_type_ast_node);

                                                    let mut object_declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    match declarator_ast_node.node_type {

                                                        AstNodeType::FunctionDeclaration => {

                                                            if let Some(func_name) = declarator_ast_node.function_name_ast_node.as_ref() {
                                                                object_declaration_ast_node.function_name_ast_node = declarator_ast_node.function_name_ast_node;
                                                            }

                                                            object_declaration_ast_node.parameters = declarator_ast_node.parameters.clone();

                                                            //
                                                            // TYPE (function return type)
                                                            //
                                                            object_declaration_ast_node.set_analyzed_data_type(data_type_ast_node.get_analyzed_data_type());

                                                            // println!("{:?}", data_type_ast_node.parameters);
                                                            object_declaration_ast_node.node_type = AstNodeType::FunctionDeclaration;
                                                            object_declaration_ast_node.rhs = Some(data_type_ast_node.id);

                                                            // peek for storage class specifier
                                                            if self.ast_stack.len() > 0 {
                                                                let storage_class_specifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                                let storage_class_specifier_ast_node = node_map.get(&storage_class_specifier_ast_node_id).unwrap();
                                                                if storage_class_specifier_ast_node.node_type == AstNodeType::StorageClassSpecifier {
                                                                    // println!("storage_class: {:?}", storage_class_specifier_ast_node.string_val);
                                                                    if storage_class_specifier_ast_node.string_val == "STATIC" {
                                                                        object_declaration_ast_node.is_static = true;
                                                                        object_declaration_ast_node.storage_class = Some(storage_class_specifier_ast_node.id);
                                                                    } else if storage_class_specifier_ast_node.string_val == "EXTERN" {
                                                                        object_declaration_ast_node.is_extern = true;
                                                                        object_declaration_ast_node.storage_class = Some(storage_class_specifier_ast_node.id);
                                                                    }
                                                                } else {
                                                                    self.ast_stack.push(storage_class_specifier_ast_node.id);
                                                                }
                                                            }

                                                            self.ast_stack.push(object_declaration_ast_node.id);
                                                        }

                                                        _ => {

                                                            // DEBUG
                                                            if debug {
                                                                println!("[Parser]: {:?}", data_type_ast_node);
                                                            }

                                                            // // DEBUG
                                                            // if !debug {
                                                            //     println!("[Parser]: ");
                                                            //     self.print_ast_stack(node_map);
                                                            // }

                                                            object_declaration_ast_node.node_type = AstNodeType::VariableDeclaration;
                                                            object_declaration_ast_node.set_analyzed_data_type(data_type_ast_node.get_analyzed_data_type());
                                                            object_declaration_ast_node.is_const = data_type_ast_node.is_const;
                                                            object_declaration_ast_node.file = file.clone();
                                                            object_declaration_ast_node.line = line;
                                                            object_declaration_ast_node.lhs = Some(data_type_ast_node.id);
                                                            object_declaration_ast_node.rhs = Some(declarator_ast_node.id);

                                                            // DEBUG
                                                            // println!("[Rule 77] object_declaration_ast_node: {:?}", object_declaration_ast_node);

                                                            // peek for initializer expression
                                                            if self.ast_stack.len() > 0 {

                                                                let initializer_expression_ast_node_id = self.ast_stack_pop().unwrap();
                                                                let initializer_expression_ast_node = node_map.get(&initializer_expression_ast_node_id).unwrap();

                                                                match initializer_expression_ast_node.node_type {
                                                                    AstNodeType::SingleInit | AstNodeType::CompoundInit => {
                                                                        object_declaration_ast_node.expression = Some(initializer_expression_ast_node_id);
                                                                    }
                                                                    _ => {
                                                                        // put it back after pop to simulate peek
                                                                        self.ast_stack.push(initializer_expression_ast_node_id);
                                                                    }
                                                                }
                                                            }

                                                            // peek for storage class specifier
                                                            if self.ast_stack.len() > 0 {
                                                                let storage_class_specifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                                let storage_class_specifier_ast_node = node_map.get(&storage_class_specifier_ast_node_id).unwrap();
                                                                if storage_class_specifier_ast_node.node_type == AstNodeType::StorageClassSpecifier {
                                                                    // println!("storage_class: {:?}", storage_class_specifier_ast_node.string_val);
                                                                    if storage_class_specifier_ast_node.string_val == "STATIC" {
                                                                        object_declaration_ast_node.is_static = true;
                                                                        object_declaration_ast_node.storage_class = Some(storage_class_specifier_ast_node_id);
                                                                    } else if storage_class_specifier_ast_node.string_val == "EXTERN" {
                                                                        object_declaration_ast_node.is_extern = true;
                                                                        object_declaration_ast_node.storage_class = Some(storage_class_specifier_ast_node_id);
                                                                    }
                                                                } else {
                                                                    // push node back to simulate peek
                                                                    self.ast_stack.push(storage_class_specifier_ast_node_id);
                                                                }
                                                            }

                                                            let mut declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                            declaration_ast_node.node_type = AstNodeType::Declaration;
                                                            declaration_ast_node.lhs = Some(object_declaration_ast_node.id);
                                                            declaration_ast_node.file = file.clone();
                                                            declaration_ast_node.line = line;

                                                            // wrap declaration into block_item
                                                            let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                            block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                            block_item_ast_node.lhs = Some(declaration_ast_node.id);
                                                            block_item_ast_node.file = file.clone();
                                                            block_item_ast_node.line = line;

                                                            self.ast_stack.push(block_item_ast_node.id);

                                                            node_map.insert(declaration_ast_node.id, declaration_ast_node);
                                                            node_map.insert(block_item_ast_node.id, block_item_ast_node);
                                                        }
                                                    }

                                                    node_map.insert(object_declaration_ast_node.id, object_declaration_ast_node);

                                                    // push inline assembly back because it was counted as part of the function
                                                    // and function AST assembly will fail without this node
                                                    if inline_assembly_ast_node_found {
                                                        for id in inline_assembly_ast_node_ids.iter().rev() {
                                                            self.ast_stack.push(*id);
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        // declaration -> declaration_specifiers SEMICOLON
                                        79 => {

                                            // TODO: is this correct?
                                            // Is there no need to add a token for the SEMICOLON???
                                            // YES: purely to get rid of confusion if someone debugs using the parse tree .dot file!

                                            //self.node_to_node("declaration", found_rule.original_id, string_buffer, debug_node_stack);

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, rule_id, String::from("declaration")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!(" {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // SEMICOLON
                                            let semicolon_debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let semicolon_debug_node = DebugNode::new(semicolon_debug_node_id, String::from(";"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", semicolon_debug_node_id, semicolon_debug_node_id, rule_id, String::from(";")).as_str());
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!(" {:?} -> {:?}\n", debug_node_id, semicolon_debug_node_id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING - this code is executed for case 2
                                            //

                                            // case 1:
                                            //
                                            // typedef struct point {
                                            //     int x;
                                            // } point_t;

                                            // case 2:
                                            //
                                            // struct point {
                                            //     int x;
                                            // };
                                            // typedef struct point point_t;

                                            if self.typedef_found {

                                                // reset
                                                self.set_typedef_active(false);
                                                self.typedef_found = false;
                                                self.last_type_specifier = String::new();
                                                self.last_source_type = String::new();

                                                if self.construct_ast {

                                                    // Rule 79 is executed for typedefs of structs only

                                                    // DEBUG
                                                    if debug {
                                                        self.print_ast_stack(node_map);
                                                    }

                                                    /*
                                                    // take the identifier from the ast stack
                                                    let new_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let new_type_ast_node = node_map.get(&new_type_ast_node_id).unwrap().clone();
                                                    // DEBUG
                                                    println!("new_type_ast_node: '{}'", &new_type_ast_node.string_val);
                                                    */

                                                    // new type name
                                                    let new_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let new_type_ast_node = node_map.get(&new_type_ast_node_id).unwrap().clone();

                                                    // DEBUG
                                                    if debug {
                                                        println!("[Parser::consume()] '{}'", &new_type_ast_node.string_val);
                                                    }

                                                    /*
                                                    // STRUCT-keyword
                                                    let lhs_struct_ast_node = node_map.get(&struct_ast_node.lhs.unwrap()).unwrap().clone();
                                                    // DEBUG
                                                    println!("lhs_struct_ast_node: '{}'", &lhs_struct_ast_node.string_val);
                                                     */

                                                    // take the TYPEDEF node from the ast stack
                                                    let typedef_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let typedef_ast_node = node_map.get(&typedef_ast_node_id).unwrap().clone();
                                                    // DEBUG
                                                    // println!("[Parser] '{}'", &typedef_ast_node.string_val);

                                                    // take the struct/union node from the ast stack
                                                    let struct_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let struct_ast_node = node_map.get(&struct_ast_node_id).unwrap().clone();
                                                    // DEBUG
                                                    // println!("[Parser] struct_ast_node: id:'{}', '{}'", &struct_ast_node.id, &struct_ast_node.string_val);

                                                    /*
                                                    // take the TYPEDEF node from the ast stack
                                                    let typedef_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let typedef_ast_node = node_map.get(&typedef_ast_node_id).unwrap().clone();
                                                    // DEBUG
                                                    println!("'{}'", &typedef_ast_node.string_val);
                                                    */

                                                    // take the new type name node from the ast stack
                                                    //let new_type_node_id = self.ast_stack_pop().unwrap();

                                                    // DEBUG
                                                    // self.print_ast_stack(node_map);

                                                    //
                                                    // TYPE-SYSTEM
                                                    //

                                                    // let mut old_type_name = rhs_struct_ast_node.string_val.clone();
                                                    // old_type_name.push_str(" ");
                                                    // old_type_name.push_str(lhs_struct_ast_node.string_val.clone().as_str());

                                                    // let new_type_name = new_type_ast_node.string_val.clone();

                                                    let new_type_name = new_type_ast_node.string_val;
                                                    let old_type_name = struct_ast_node.string_val;

                                                    // DEBUG
                                                    if debug {
                                                        println!("[Parser] new type name: '{}'", &new_type_name);
                                                        println!("[Parser] old type name: '{}'", &old_type_name);
                                                    }

                                                    // DEBUG
                                                    if debug {
                                                        if LOWER_CASE_TYPES {
                                                            println!("[Parser] [TYPE-SYSTEM-2] Typedeffing: '{}' -> '{}'",
                                                                old_type_name.to_lowercase(), new_type_name);
                                                        } else {
                                                            println!("[Parser] [TYPE-SYSTEM-2] Typedeffing: '{}' -> '{}'",
                                                                old_type_name, new_type_name);
                                                        }
                                                        println!("[Parser] struct: {:?}", self.struct_decl);
                                                    }

                                                    // println!("new_type_name: '{:?}'", new_type_name);

                                                    // handle type system here
                                                    {
                                                        let mut ts = self.type_system.borrow_mut();

                                                        if LOWER_CASE_TYPES {
                                                            ts.insert(
                                                                new_type_name.clone().to_lowercase(),
                                                                DataType::DataTypeStruct(self.struct_decl.clone()));
                                                        } else {
                                                            ts.insert(
                                                                new_type_name.clone(),
                                                                DataType::DataTypeStruct(self.struct_decl.clone()));
                                                        }
                                                    }

                                                    //
                                                    // insert the typedef back into the AST
                                                    //

                                                    /*

                                                    let mut old_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    old_type_ast_node.node_type = AstNodeType::Identifier;
                                                    old_type_ast_node.string_val = String::from(old_type_name);
                                                    old_type_ast_node.file = file.clone();
                                                    old_type_ast_node.line = line;

                                                    let mut new_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    new_type_ast_node.node_type = AstNodeType::Identifier;
                                                    new_type_ast_node.string_val = String::from(new_type_name);
                                                    new_type_ast_node.file = file.clone();
                                                    new_type_ast_node.line = line;

                                                    let mut typedef_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    typedef_ast_node.node_type = AstNodeType::Typedef;
                                                    typedef_ast_node.string_val = String::from("TYPEDEF");
                                                    typedef_ast_node.lhs = Some(new_type_ast_node.id.clone());
                                                    typedef_ast_node.rhs = Some(old_type_ast_node.id.clone());
                                                    typedef_ast_node.file = file.clone();
                                                    typedef_ast_node.line = line;
                                                    self.ast_stack.push(typedef_ast_node.id);
                                                    node_map.insert(typedef_ast_node.id, typedef_ast_node);

                                                    node_map.insert(new_type_ast_node.id, new_type_ast_node);
                                                    node_map.insert(old_type_ast_node.id, old_type_ast_node);

                                                    */
                                                }
                                            }
                                        }

                                        // Rule 79: declaration_specifiers -> storage_class_specifier declaration_specifiers
                                        // e.g. declaration_specifiers -> TYPEDEF + [unsigned CHAR]
                                        // e.g. declaration_specifiers -> TYPEDEF + [CHAR]
                                        80 => {

                                            // DEBUG
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration_specifiers"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration_specifiers")).as_str());

                                            // DEBUG
                                            // print the debug_node stack
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // take old node from stack - declaration_specifiers
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // DEBUG
                                            // print the debug_node stack
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // take old node from stack - storage_class_specifier
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // DEBUG
                                            // print the debug_node stack
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - Rule 79: declaration_specifiers -> storage_class_specifier declaration_specifiers
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                //self.print_ast_stack(node_map);

                                                // let ast_node_id = self.ast_stack_pop().unwrap();
                                                // let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();
                                                // ast_node.string_val = String::from("typedef");

                                                // self.ast_stack.push(ast_node_id);

                                                if self.is_typedef_active() {
                                                    //self.node_to_node("typedef", found_rule.original_id, string_buffer, debug_node_stack);

                                                    //move into Rule 77 declaration!!!!
                                                    // test:
                                                    //typedef unsigned byte uint8_t;
                                                    //typedef unsigned char uint8_t;
                                                    //typedef signed char int8_t;
                                                    //typedef char int8_t;
                                                    //typedef byte uint8_t;
                                                    //typedef struct point point_t;

                                                    // DEBUG
                                                    // self.print_ast_stack(node_map);

                                                    let insert_typedef_ast_node = false;
                                                    if insert_typedef_ast_node {

                                                        let rhs_node_id = self.ast_stack_pop().unwrap();
                                                        // DEBUG
                                                        if debug {
                                                            let rhs_ast_node = node_map.get(&rhs_node_id).unwrap().clone();
                                                            println!("[Parser] RHS: '{}'", &rhs_ast_node.string_val);
                                                        }

                                                        let lhs_node_id = self.ast_stack_pop().unwrap();
                                                        // DEBUG
                                                        if debug {
                                                            let lhs_ast_node = node_map.get(&rhs_node_id).unwrap().clone();
                                                            println!("[Parser] LHS: '{}'", &lhs_ast_node.string_val);
                                                        }

                                                        let mut typedef_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                        typedef_ast_node.node_type = AstNodeType::Typedef;
                                                        typedef_ast_node.string_val = String::from("typedef");
                                                        typedef_ast_node.lhs = Some(lhs_node_id);
                                                        typedef_ast_node.rhs = Some(rhs_node_id);
                                                        typedef_ast_node.file = file.clone();
                                                        typedef_ast_node.line = line;

                                                        self.ast_stack.push(typedef_ast_node.id);

                                                        node_map.insert(typedef_ast_node.id, typedef_ast_node);
                                                    }
                                                }
                                            }

                                            // if self.is_typedef_active() {
                                            //     println!("is_typedef_active");
                                            //     self.set_typedef_active(false);
                                            // }
                                        }

                                        // 80;declaration_specifiers;storage_class_specifier
                                        // declaration_specifiers -> storage_class_specifier
                                        81 => {
                                            self.node_to_node("declaration_specifiers", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // Rule 82; declaration_specifiers -> type_specifier declaration_specifiers
                                        // example:
                                        // unsigned char a;
                                        82 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration_specifiers"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration_specifiers")).as_str());

                                            // type_specifier
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // declaration_specifiers
                                            // take old node from stack
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - declaration_specifiers -> type_specifier declaration_specifiers
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let mut data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap().clone();

                                                // DEBUG
                                                if debug {
                                                    println!("[Parser] Rule 82 - data_type_ast_node: {:?}", data_type_ast_node);
                                                }

                                                let type_specifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                let type_specifier_ast_node = node_map.get(&type_specifier_ast_node_id).unwrap().clone();

                                                // DEBUG
                                                if debug {
                                                    println!("[Parser] Rule 82 - type_specifier_ast_node: {:?}", type_specifier_ast_node);
                                                }

                                                // figure out which type specifier is added to the type and
                                                // update the node accordingly
                                                match type_specifier_ast_node.node_type {
                                                    AstNodeType::TypeSpecifier(specifier_value) => {
                                                        if specifier_value == "unsigned" {
                                                            // add UInt, ULong
                                                            let temp_string = data_type_ast_node.string_val.clone();
                                                            // println!("[Parser] 1 {}", temp_string);
                                                            let mut new_type_string = String::from("u");
                                                            new_type_string.push_str(&temp_string);

                                                            let new_data_type = DataType::from_str(new_type_string.as_str()).expect("");
                                                            data_type_ast_node.string_val = new_type_string;
                                                            data_type_ast_node.node_type = from_data_type(&new_data_type); // ConstUChar;
                                                            data_type_ast_node.set_analyzed_data_type(new_data_type);

                                                            // update node after change
                                                            node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                        } else {
                                                            //todo!("Handle: {:?}", specifier_value);
                                                        }
                                                    }
                                                    AstNodeType::StructureDeclaration => {
                                                        //let temp_string = data_type_ast_node.string_val.clone();
                                                        //println!("temp_string: {}", temp_string);
                                                        //panic!();

                                                        // struct specifier as in
                                                        // typedef struct tagWNDCLASSW WNDCLASSW
                                                    }
                                                    AstNodeType::Structure => {
                                                        // struct specifier as in
                                                        // typedef struct tagWNDCLASSW WNDCLASSW

                                                        //let temp_string = data_type_ast_node.string_val.clone();
                                                        //println!("temp_string: {}", temp_string);

                                                        //let new_data_type = DataType::from_str(temp_string.as_str()).expect("");
                                                        //data_type_ast_node.string_val = temp_string;
                                                        //data_type_ast_node.node_type = from_data_type(&new_data_type); // ConstUChar;
                                                        //data_type_ast_node.set_analyzed_data_type(new_data_type);

                                                        //// update node after change
                                                        //node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                                    }
                                                    _ => {
                                                        todo!("Handle: {:?}", type_specifier_ast_node.node_type);
                                                    }
                                                }

                                                // place changed not back onto the stack
                                                self.ast_stack.push(data_type_ast_node_id);
                                            }
                                        }

                                        // declaration_specifiers -> type_specifier
                                        // example:
                                        // unsigned char a;
                                        83 => {
                                            self.node_to_node("declaration_specifiers", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 84; declaration_specifiers -> type_qualifier declaration_specifiers
                                        84 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration_specifiers"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration_specifiers")).as_str());

                                            // declaration_specifiers
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("Label: {}", old_debug_node.label);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // type_qualifier
                                            // take old node from stack
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            // println!("Label: {}", declarator_node.label);
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - declaration_specifiers -> type_qualifier declaration_specifiers
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                let data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let mut data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap().clone();

                                                // DEBUG
                                                // println!("[Rule 83] data_type_ast_node: {:?}", data_type_ast_node);

                                                // add UInt, ULong
                                                let temp_string = data_type_ast_node.string_val.clone();
                                                // println!("[Parser] 2 {}", temp_string);
                                                // let mut new_type_string = String::from("u");
                                                // new_type_string.push_str(&temp_string);
                                                //data_type_ast_node.string_val = new_type_string;
                                                data_type_ast_node.string_val = temp_string;

                                                let type_qualifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                let type_qualifier_ast_node = node_map.get(&type_qualifier_ast_node_id).unwrap().clone();

                                                // // DEBUG
                                                // println!("[Rule 83] type_qualifier_ast_node: {:?}", type_qualifier_ast_node);
                                                // println!("[Rule 83] ");

                                                if type_qualifier_ast_node.string_val.to_lowercase() == "const" {
                                                    data_type_ast_node.is_const = true;
                                                }

                                                // update node
                                                node_map.insert(data_type_ast_node_id, data_type_ast_node);

                                                self.ast_stack.push(data_type_ast_node_id);
                                            }
                                        }

                                        // 85;declaration_specifiers;type_qualifier
                                        85 => {
                                            todo!();
                                        }

                                        // init_declarator_list -> init_declarator COMMA init_declarator_list
                                        86 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("init_declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("init_declarator")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ,
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from(","));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from(",")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // init_declarator_list -> init_declarator
                                        87 => {
                                            self.node_to_node("init_declarator_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // init_declarator -> declarator EQUALS_SIGN initializer
                                        88 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("init_declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("init_declarator")).as_str());

                                            // take old node from stack - declarator
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // = EQUALS_SIGN
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("=")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - initializer
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - init_declarator -> declarator EQUALS_SIGN initializer
                                            //

                                            if self.construct_ast {

                                                if self.direct_declarator_counter > 1 {

                                                    let mut compound_init_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    compound_init_ast_node.node_type = AstNodeType::CompoundInit;
                                                    compound_init_ast_node.file = file.clone();
                                                    compound_init_ast_node.line = line;

                                                    // DEBUG
                                                    if debug {
                                                        println!("direct_declarator_counter: {}", self.direct_declarator_counter);
                                                    }

                                                    for i in 0..self.direct_declarator_counter {

                                                        let initializer_ast_node_id = self.ast_stack_pop().unwrap();

                                                        // DEBUG
                                                        if debug {
                                                            println!("{:?}", initializer_ast_node_id);
                                                        }

                                                        let node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                        let mut expr_ast_node: AstNode = AstNode::new(node_id);
                                                        expr_ast_node.node_type = AstNodeType::Expression;
                                                        expr_ast_node.lhs = Some(initializer_ast_node_id);
                                                        expr_ast_node.file = file.clone();
                                                        expr_ast_node.line = line;

                                                        compound_init_ast_node.block_items.push(expr_ast_node.id);

                                                        self.direct_declarator_counter = self.direct_declarator_counter - 1;

                                                        node_map.insert(expr_ast_node.id, expr_ast_node);
                                                    }

                                                    let identifier_ast_node = self.ast_stack_pop().unwrap();
                                                    // println!("{:?}", identifier_ast_node);

                                                    let datatype_ast_node = self.ast_stack_pop().unwrap();
                                                    // println!("{:?}", datatype_ast_node);

                                                    // Format:
                                                    // 1st pop: identifier
                                                    // 2nd pop: data type of function return or variable
                                                    // 3rd pop: initializer expression

                                                    self.ast_stack.push(compound_init_ast_node.id); // 3rd pop: initializer expression

                                                    // let lhs_ast_node = self.ast_stack_pop().unwrap(); // name, identifier
                                                    self.ast_stack.push(datatype_ast_node); // 2nd pop: data type of function return or variable

                                                    // let rhs_ast_node = self.ast_stack_pop().unwrap(); // value expression
                                                    self.ast_stack.push(identifier_ast_node); // 1st pop: identifier

                                                    node_map.insert(compound_init_ast_node.id, compound_init_ast_node);

                                                } else if self.direct_declarator_counter == 1 {

                                                    let initializer_ast_node = self.ast_stack_pop().unwrap();

                                                    let mut expr_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expr_ast_node.node_type = AstNodeType::Expression;
                                                    expr_ast_node.lhs = Some(initializer_ast_node);
                                                    expr_ast_node.file = file.clone();
                                                    expr_ast_node.line = line;
                                                    // println!("{:?}", expr_ast_node);

                                                    let mut single_init_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    single_init_ast_node.node_type = AstNodeType::SingleInit;
                                                    single_init_ast_node.lhs = Some(expr_ast_node.id);
                                                    single_init_ast_node.file = file.clone();
                                                    single_init_ast_node.line = line;

                                                    self.direct_declarator_counter = self.direct_declarator_counter - 1;

                                                    let identifier_ast_node = self.ast_stack_pop().unwrap();
                                                    // println!("{:?}", identifier_ast_node);

                                                    let datatype_ast_node = self.ast_stack_pop().unwrap();
                                                    // println!("{:?}", datatype_ast_node);

                                                    // Format:
                                                    // 1st pop: identifier
                                                    // 2nd pop: data type of function return or variable
                                                    // 3rd pop: initializer expression

                                                    self.ast_stack.push(single_init_ast_node.id); // 3rd pop: initializer expression

                                                    // let lhs_ast_node = self.ast_stack_pop().unwrap(); // name, identifier
                                                    self.ast_stack.push(datatype_ast_node); // 2nd pop: data type of function return or variable

                                                    // let rhs_ast_node = self.ast_stack_pop().unwrap(); // value expression
                                                    self.ast_stack.push(identifier_ast_node); // 1st pop: identifier

                                                    node_map.insert(expr_ast_node.id, expr_ast_node);
                                                    node_map.insert(single_init_ast_node.id, single_init_ast_node);
                                                }
                                            }
                                        }

                                        // init_declarator -> declarator
                                        89 => {
                                            self.node_to_node("init_declarator", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // storage_class_specifier -> TYPEDEF
                                        90 => {

                                            // DEBUG
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("storage_class_specifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("storage_class_specifier")).as_str());

                                            // create another new node for the TYPEDEF keyword
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("TYPEDEF"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("TYPEDEF")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING
                                            //

                                            self.typedef_found = true;
                                            self.set_typedef_active(true);

                                            //
                                            // AST - storage_class_specifier -> TYPEDEF
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::StorageClassSpecifier;
                                                ast_node.string_val = String::from("TYPEDEF");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // storage_class_specifier -> EXTERN
                                        91 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("storage_class_specifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("storage_class_specifier")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("EXTERN"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("EXTERN")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - storage_class_specifier -> EXTERN
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::StorageClassSpecifier;
                                                ast_node.string_val = String::from("EXTERN");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // storage_class_specifier -> STATIC
                                        92 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("storage_class_specifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("storage_class_specifier")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("STATIC"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("STATIC")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - storage_class_specifier -> STATIC
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::StorageClassSpecifier;
                                                ast_node.string_val = String::from("STATIC");
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 93;storage_class_specifier;AUTO
                                        93 => {
                                            todo!();
                                        }

                                        // 94;storage_class_specifier;REGISTER
                                        94 => {
                                            todo!();
                                        }

                                        // type_specifier -> VOID
                                        95 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (94)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (94)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("VOID"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", type_node_id, String::from("VOID")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> VOID
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("void");
                                                ast_node.set_analyzed_data_type(DataType::from_str("void").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> BOOL
                                        96 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (95)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (95)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("_Bool"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", type_node_id, type_node_id, rule_id, String::from("_Bool")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> BOOL
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("_Bool");
                                                ast_node.set_analyzed_data_type(DataType::from_str("_Bool").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> CHAR
                                        97 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (96)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (96)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("CHAR"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", type_node_id, type_node_id, rule_id, String::from("CHAR")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> CHAR
                                            //

                                            if self.construct_ast {

                                                let ast_node_id = self.get_new_ast_node_id();

                                                // println!("ast_node_id: {}", ast_node_id);

                                                let mut ast_node: AstNode = AstNode::new(ast_node_id);
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("char");
                                                ast_node.set_analyzed_data_type(DataType::from_str("char").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }


                                        }

                                        // type_specifier -> SHORT
                                        98 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (97)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (97)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("SHORT"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", type_node_id, type_node_id, String::from("SHORT")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> SHORT
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("short");
                                                ast_node.set_analyzed_data_type(DataType::from_str("short").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> INT
                                        99 => {

                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (98)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (98)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("INT"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", type_node_id, type_node_id, String::from("INT")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> INT
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("int");
                                                ast_node.set_analyzed_data_type(DataType::from_str("int").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> LONG
                                        100 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (99)"));
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (99)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("LONG"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", type_node_id, type_node_id, String::from("LONG")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> LONG
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("long");
                                                ast_node.set_analyzed_data_type(DataType::from_str("long").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> FLOAT
                                        101 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (100)"));
                                            debug_node_stack.push(debug_node);
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (100)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("FLOAT"));
                                            // debug_node_stack.push(debug_node);
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("FLOAT")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            //
                                            // AST - type_specifier -> FLOAT
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("float");
                                                ast_node.set_analyzed_data_type(DataType::from_str("float").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> DOUBLE
                                        102 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (101)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", debug_node_id, debug_node_id, String::from("type_specifier (101)")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("DOUBLE"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", type_node_id, type_node_id, String::from("DOUBLE")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> DOUBLE
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;
                                                ast_node.string_val = String::from("double");
                                                ast_node.set_analyzed_data_type(DataType::from_str("double").unwrap());
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // type_specifier -> SIGNED
                                        103 => {
                                            // retrieve terminal of SIGNED
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("[Parser::consume()] [108] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (102)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", debug_node_id, debug_node_id, String::from("type_specifier (102)")).as_str());

                                            // signed
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            // debug_node_stack.push(debug_node);
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - type_specifier -> SIGNED
                                            //

                                            if self.construct_ast {

                                                let mut type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                type_ast_node.node_type = AstNodeType::TypeSpecifier(String::from("signed"));
                                                type_ast_node.string_val = value.clone();
                                                type_ast_node.file = file.clone();
                                                type_ast_node.line = line;

                                                self.ast_stack.push(type_ast_node.id);

                                                node_map.insert(type_ast_node.id, type_ast_node);
                                            }
                                        }

                                        // type_specifier -> UNSIGNED
                                        104 => {
                                            // retrieve terminal of UNSIGNED
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("[Parser::consume()] [108] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (103)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (103)")).as_str());

                                            // unsigned
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            // debug_node_stack.push(debug_node);
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - type_specifier -> UNSIGNED
                                            //

                                            if self.construct_ast {

                                                let mut type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                type_ast_node.node_type = AstNodeType::TypeSpecifier(String::from("unsigned"));
                                                type_ast_node.string_val = value.clone();
                                                type_ast_node.file = file.clone();
                                                type_ast_node.line = line;

                                                // println!("[Parser] Rule 104. ast_node: {:?}", type_ast_node);

                                                self.ast_stack.push(type_ast_node.id);

                                                node_map.insert(type_ast_node.id, type_ast_node);
                                            }
                                        }

                                        // type_specifier -> struct_or_union_specifier
                                        105 => {
                                            self.node_to_node("type_specifier (Rule: 104)", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // type_specifier -> enum_specifier
                                        106 => {
                                            self.node_to_node("type_specifier (Rule: 105)", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // type_specifier -> TYPE_NAME
                                        107 => {

                                            //
                                            // This rule is reduced for struct typedefs
                                            // typedef struct point point_t;
                                            //
                                            // It is not reduced for simple typedefs
                                            // typedef unsigned char uint8_t
                                            // typedef char int8_t
                                            //
                                            // it is also reduced for typedeffed types

                                            // retrieve terminal TYPE_NAME
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // DEBUG
                                                // println!("[Parser::consume()] [106] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                            }

                                            // DEBUG
                                            // println!("[Parser::consume()] [106] value: '{}'", value);

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_specifier (Rule: 106)"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_specifier (Rule: 106)")).as_str());

                                            // IDENTIFIER
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            // // DATA_TYPE
                                            // let datatype_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            // let datatype_node = DebugNode::new(datatype_node_id, String::from("hund!"));
                                            // // debug_node_stack.push(debug_node);
                                            // string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", datatype_node_id, datatype_node_id, value.clone()).as_str());
                                            // string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node.id).as_str());

                                            // debug_node_stack.push(datatype_node);
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING
                                            //

                                            // Store the type_specifier so that if a typedef is detected later,
                                            // the parser remembers the name of the newly created type
                                            self.last_type_specifier = value.clone();

                                            self.lexer_produce_type_name = false;

                                            //
                                            // AST - declaration_specifiers -> type_qualifier declaration_specifiers
                                            //

                                            if self.construct_ast {

                                                if self.is_typedef_active {

                                                    // for the case where a struct is typedeffed
                                                    // e.g.
                                                    // struct point {
                                                    //     unsigned int x;
                                                    //     signed int y;
                                                    //     int z;
                                                    // };
                                                    // typedef struct point point_t;

                                                    let ast_node_id = self.get_new_ast_node_id();
                                                    let mut type_ast_node: AstNode = AstNode::new(ast_node_id);

                                                    // println!("value: '{}'", value);

                                                    let ts = self.type_system.borrow_mut();
                                                    if ts.contains_key(&value) {
                                                        let data_type: &DataType = ts.get(&value).unwrap();
                                                        // DEBUG
                                                        // println!("data_type: {}", data_type);
                                                        // println!("");
                                                        type_ast_node.node_type = from_data_type(&data_type);
                                                        // if data_type.is_struct {
                                                        //     type_ast_node.node_type = AstNodeType::StructureDeclaration;
                                                        // } else {
                                                        //     type_ast_node.node_type = from_data_type(&data_type);
                                                        // }
                                                    } else {
                                                        // TODO: rebuild the entire typedef system!
                                                        // This is so convoluted! I do not know why it works!
                                                        // The entire typedef detection system needs to be recreated!
                                                        // It is a mess
                                                        type_ast_node.node_type = AstNodeType::StructureDeclaration;
                                                    }
                                                    type_ast_node.string_val = value.clone();
                                                    type_ast_node.file = file.clone();
                                                    type_ast_node.line = line;

                                                    // DEBUG
                                                    if debug {
                                                        println!("type_ast_node: {:?}", type_ast_node);
                                                    }

                                                    self.ast_stack.push(type_ast_node.id);

                                                    node_map.insert(type_ast_node.id, type_ast_node);

                                                } else {

                                                    // typedef unsigned char uint8_t;
                                                    // struct point {
                                                    //     uint8_t custom_define;
                                                    // };

                                                    // for the case where a struct member is created

                                                    let mut type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    type_ast_node.node_type = AstNodeType::TypeSpecifier(value.clone());
                                                    type_ast_node.string_val = value.clone();
                                                    type_ast_node.file = file.clone();
                                                    type_ast_node.line = line;

                                                    self.ast_stack.push(type_ast_node.id);

                                                    node_map.insert(type_ast_node.id, type_ast_node);

                                                }
                                            }
                                        }

                                        // 108; struct_or_union_specifier -> struct_or_union IDENTIFIER OPENING_CURLY_BRACKET struct_declaration_list CLOSING_CURLY_BRACKET
                                        108 => {

                                            // DEBUG
                                            // println!("debug_node_stack: {:?}", debug_node_stack);

                                            // retrieve struct name
                                            // the first value is a whitespace character
                                            // the second value is the struct name
                                            let mut value_index = 0;
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {

                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("[Parser::consume()] [106] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);

                                                // break at index 1 because after index 1 the CURLY brackets appear
                                                if value_index == 1 {
                                                    break;
                                                }

                                                value_index = value_index + 1;
                                            }

                                            // IDENTIFIER
                                            // println!("IDENTIFIER: '{}'", value);

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_or_union_specifier"));
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_or_union_specifier")).as_str());

                                            // create new node id
                                            // create new node with node id and label
                                            let mut identifier_label = String::from("Identifier: '");
                                            identifier_label.push_str(value.clone().as_str());
                                            identifier_label.push_str("'");
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, identifier_label.clone());
                                            string_buffer.push_str(format!("{} [label=\"{} {}\"]\n",
                                                identifier_node_id, identifier_node_id, identifier_label.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, identifier_node_id).as_str());

                                            // push new node to stack
                                            // debug_node_stack.push(identifier_node);

                                            //
                                            // LHS - struct_declaration_list
                                            //

                                            // take old node from stack - struct_declaration_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            //
                                            // RHS
                                            //

                                            // OPENING_CURLY_BRACKET

                                            // take old node from stack - struct_or_union
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // CLOSING_CURLY_BRACKET

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - struct_or_union_specifier -> struct_or_union IDENTIFIER OPENING_CURLY_BRACKET struct_declaration_list CLOSING_CURLY_BRACKET
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let mut struct_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                struct_ast_node.node_type = AstNodeType::StructureDeclaration;
                                                struct_ast_node.string_val = value.clone();
                                                struct_ast_node.file = file.clone();
                                                struct_ast_node.line = line;

                                                let struct_tag = value.clone();

                                                self.struct_decl = StructDecl::new();
                                                self.struct_decl.tag = struct_tag.clone();

                                                // the stack contains the struct members in inverse order
                                                // The members have been placed on the stack by ???

                                                // The order matters for memory layout
                                                // invert the order
                                                let mut reverse = Vec::<usize>::new();

                                                // this iterates over all members of the struct
                                                let counter = self.struct_field_counter;
                                                // println!("struct_field_counter: {}", counter);
                                                for i in 0..counter {
                                                    reverse.push(self.ast_stack_pop().unwrap());
                                                }

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                for i in 0..reverse.len() {

                                                    // TODO TYPE-SYSTEM
                                                    // TODO create StructDeclMember here. Move out of identifier visitor

                                                    let member_declaration_ast_node_id = reverse.get(counter-i-1).unwrap();
                                                    struct_ast_node.block_items.push(member_declaration_ast_node_id.clone());

                                                    let member_declaration_node =
                                                        node_map.get(&member_declaration_ast_node_id).unwrap().clone();

                                                    // DEBUG
                                                    if debug {
                                                        println!("{:?}", member_declaration_node);
                                                    }

                                                    let mut struct_member = StructDeclMember::new();

                                                    // RHS - member name
                                                    // assign name to new struct_member object
                                                    if let Some(member_name_node_id) = member_declaration_node.rhs {
                                                        let member_name_node = node_map.get(&member_name_node_id).unwrap().clone();
                                                        struct_member.member_name = member_name_node.string_val.clone();
                                                    } else {
                                                        panic!("Struct field needs a name!");
                                                    }

                                                    // LHS - assign datatype to new struct_member object
                                                    if let Some(member_type_node_id) = member_declaration_node.lhs {

                                                        // DEBUG
                                                        //self.print_ast_stack(node_map);

                                                        let member_type_node = node_map.get(&member_type_node_id).unwrap().clone();
                                                        let mut member_type_as_string = member_type_node.string_val.clone();

                                                        // can either be a DataType or a MemberTypeDecl
                                                        // for 'int' there will be a DataType node
                                                        // for 'unsigned int', there will be a MemberTypeDecl
                                                        match member_type_node.node_type {

                                                            AstNodeType::MemberTypeDeclaration => {

                                                                // for types with additinonal type specifier (unsigned, signed)

                                                                let lhs_ast_node_id = member_type_node.lhs.unwrap();
                                                                let lhs_ast_node = node_map.get(&lhs_ast_node_id).unwrap().clone();
                                                                let type_as_string = lhs_ast_node.string_val;
                                                                // println!("[Parser] type_as_string: '{}'", type_as_string);

                                                                let rhs_ast_node_id = member_type_node.rhs.unwrap();
                                                                let rhs_ast_node = node_map.get(&rhs_ast_node_id).unwrap().clone();
                                                                let type_specifier_as_string = rhs_ast_node.string_val;
                                                                // println!("[Parser] type_specifier_as_string: '{}'", type_specifier_as_string);

                                                                // let member_data_type = DataType::from_string();

                                                                member_type_as_string = String::from("type_specifier_as_string");
                                                                member_type_as_string.push_str(" ");
                                                                member_type_as_string.push_str(type_as_string.as_str());
                                                            }

                                                            _ => {
                                                                // DEBUG
                                                                if debug {
                                                                    println!("[Parser] member_type_node: '{:?}'", member_type_node);
                                                                    println!("[Parser] member_type_node.string_val: '{}'", &member_type_node.string_val);
                                                                    println!("[Parser] type_ast_node.node_type: '{:?}'", &member_type_node.node_type);
                                                                    println!("[Parser] type_ast_node.analyzed_data_type: '{:?}'", &member_type_node.analyzed_data_type);
                                                                }
                                                            }
                                                        }

                                                        // ASSERT
                                                        assert!(member_type_as_string.len() > 0,
                                                            "[PARSER Rule:107][ASSERT] Need a type name for type system lookup!");

                                                        match member_type_node.node_type {

                                                            AstNodeType::Structure => {

                                                                // DEBUG
                                                                // println!("[Parser][Rule 107] member_type_as_string: '{}'", member_type_as_string);

                                                                let ts = self.type_system.borrow();

                                                                let data_type: DataType;
                                                                if LOWER_CASE_TYPES {
                                                                    data_type = ts.get(&member_type_as_string.to_lowercase()).unwrap().clone();
                                                                } else {
                                                                    data_type = ts.get(&member_type_as_string).unwrap().clone();
                                                                }

                                                                struct_member.data_type = data_type;
                                                                struct_member.member_type = member_type_as_string.clone();
                                                            }

                                                            AstNodeType::StructureDeclaration => {
                                                                // let member_type_node_lhs = node_map.get(&member_type_node.lhs.unwrap()).unwrap().clone();
                                                                // let member_type_node_rhs = node_map.get(&member_type_node.rhs.unwrap()).unwrap().clone();

                                                                // // build a string (e.g. unsigned int)
                                                                // let mut data = member_type_node_rhs.string_val.clone();
                                                                // data.push_str(" ");
                                                                // data.push_str(member_type_node_lhs.string_val.clone().as_str());

                                                                // // string
                                                                // struct_member.member_type = data;

                                                                let ts = self.type_system.borrow();
                                                                let data_type: DataType;
                                                                if LOWER_CASE_TYPES {
                                                                    data_type = ts.get(&member_type_as_string.to_lowercase()).unwrap().clone();
                                                                } else {
                                                                    data_type = ts.get(&member_type_as_string).unwrap().clone();
                                                                }

                                                                // println!("data_type: {}", data_type);

                                                                // let data_type = DataType::from_str(&member_type_node_lhs.string_val.clone()).expect("REASON");
                                                                struct_member.data_type = data_type;
                                                                struct_member.member_type = member_type_as_string.clone();
                                                            }

                                                            AstNodeType::MemberTypeDeclaration => {
                                                                let member_type_node_lhs = node_map.get(&member_type_node.lhs.unwrap()).unwrap().clone();
                                                                let member_type_node_rhs = node_map.get(&member_type_node.rhs.unwrap()).unwrap().clone();

                                                                // build a string (e.g. unsigned int)
                                                                let mut data = member_type_node_rhs.string_val.clone();
                                                                data.push_str(" ");
                                                                data.push_str(member_type_node_lhs.string_val.clone().as_str());

                                                                // string
                                                                struct_member.member_type = data.clone();

                                                                //let data_type = DataType::from_str(&member_type_node_lhs.string_val.clone()).expect("REASON");
                                                                let data_type = DataType::from_str(&data).expect("REASON");
                                                                struct_member.data_type = data_type;
                                                            }

                                                            AstNodeType::DataType => {
                                                                let type_as_string = member_type_node.string_val;

                                                                // DEBUG
                                                                if debug {
                                                                    println!("[Parser][AstNodeType::DataType] type_as_string: '{}'", type_as_string);
                                                                }

                                                                struct_member.member_type = type_as_string.clone();

                                                                // DEBUG
                                                                // println!("[PARSER][Rule: 107] type_as_string: '{}'", type_as_string);

                                                                //struct_member.data_type = DataType::DataTypeUnknown;

                                                                let ts = self.type_system.borrow();
                                                                let data_type: DataType;
                                                                if LOWER_CASE_TYPES {
                                                                    data_type = ts.get(&type_as_string.to_lowercase()).unwrap().clone();
                                                                } else {
                                                                    data_type = ts.get(&type_as_string).unwrap().clone();
                                                                }

                                                                // let data_type = DataType::from_str(&type_as_string).expect("[Parser][Rule: 107] REASON");
                                                                struct_member.data_type = data_type;
                                                            }

                                                            AstNodeType::Array => {
                                                                // println!("{:?}", member_type_node);
                                                                let member_type_node_lhs = node_map.get(&member_type_node.lhs.unwrap()).unwrap().clone();
                                                                // println!("{:?}", member_type_node_lhs);

                                                                if debug {
                                                                    println!("type_ast_node: '{}'", &member_type_node.string_val);
                                                                    println!("type_ast_node.node_type: '{:?}'", &member_type_node.node_type);
                                                                }

                                                                // the datatype of the elements of the array
                                                                // This type cannot be used, because it is a default value which has
                                                                // never been updated. Use the type from the struct-member node.
                                                                // The struct-member node contains the correctly parsed type.
                                                                //let array_data_type_as_string = member_type_node_lhs.analyzed_data_type;
                                                                let array_data_type_as_string = member_type_node.string_val;

                                                                // the length of the array
                                                                let array_length_as_string = member_type_node_lhs.string_val;

                                                                // struct-member name
                                                                let name = struct_member.member_name.clone();

                                                                if debug {
                                                                    println!("Found struct-member (Name: '{}') of type array: {}[{}]", name, array_data_type_as_string, array_length_as_string);
                                                                    println!("");
                                                                }

                                                                let mut type_as_string: String = String::new();
                                                                type_as_string.push_str(array_data_type_as_string.as_str());
                                                                type_as_string.push_str("[");
                                                                type_as_string.push_str(array_length_as_string.as_str());
                                                                type_as_string.push_str("]");

                                                                struct_member.member_type = type_as_string;

                                                                let ts = self.type_system.borrow();
                                                                let data_type: DataType = ts.get(&array_data_type_as_string).unwrap().clone();

                                                                //println!("{}", data_type);

                                                                let len: usize = usize::from_str_radix(&array_length_as_string, 10).expect("REASON");
                                                                let len_option = Some(len);

                                                                let data_type = DataType::DataTypeArray(Box::new(data_type), len_option);

                                                                // DEBUG
                                                                if debug {
                                                                    println!("data_type: {}", &data_type);
                                                                    println!("");
                                                                }

                                                                struct_member.data_type = data_type;
                                                            }

                                                            AstNodeType::TypeSpecifier(_) => {
                                                                let type_as_string = member_type_node.string_val;
                                                                struct_member.member_type = type_as_string.clone();

                                                                let data_type = DataType::DataTypeTypedeffed(type_as_string.clone());
                                                                struct_member.data_type = data_type;
                                                            }

                                                            AstNodeType::Pointer => {
                                                                // DEBUG
                                                                // println!("[Parser][AstNodeType::Pointer]  type_as_string: '{}'", member_type_node.analyzed_data_type);

                                                                struct_member.member_type = member_type_node.get_analyzed_data_type().to_string();

                                                                let dataT = member_type_node.get_analyzed_data_type();
                                                                //let data_type = DataType::DataTypePointer(Box::new(dataT));
                                                                let data_type = dataT;
                                                                struct_member.data_type = data_type;
                                                            }

                                                            _ => {
                                                                panic!("Unexpected: {:?} in '{:?}'", member_type_node.node_type, member_type_node);
                                                            }
                                                        }

                                                    } else {

                                                        struct_member.member_name = struct_member.member_name.clone();
                                                        struct_member.data_type = member_declaration_node.get_analyzed_data_type().clone();

                                                    }

                                                    assert_ne!(struct_member.member_name, "", "Need name!");
                                                    assert_ne!(struct_member.data_type, DataType::DataTypeUnknown, "Need datatype!");

                                                    self.struct_decl.members.push(struct_member);
                                                }

                                                // DEBUG
                                                if debug {
                                                    println!("[PARSER::struct_decl]\n{:?}", &self.struct_decl);
                                                }

                                                // DEBUG
                                                if debug {
                                                    if LOWER_CASE_TYPES {
                                                        println!("[TYPE-SYSTEM-3] Inserting Struct Type: '{}'", &struct_tag.to_lowercase());
                                                    } else {
                                                        println!("[TYPE-SYSTEM-3] Inserting Struct Type: '{}'", &struct_tag);
                                                    }
                                                }

                                                let struct_declaration_ast_node = self.ast_stack_pop().unwrap();
                                                let struct_tag_clone = struct_tag.clone();
                                                let struct_decl_clone = self.struct_decl.clone();
                                                let temp_data_type = DataType::DataTypeStruct(struct_decl_clone);

                                                // insert the struct into the type-system
                                                let mut ts = self.type_system.borrow_mut();

                                                if LOWER_CASE_TYPES {
                                                    ts.insert(struct_tag_clone.to_lowercase(), temp_data_type);
                                                } else {
                                                    ts.insert(struct_tag_clone, temp_data_type);
                                                }

                                                // reset
                                                self.struct_field_counter = 0;

                                                // struct declaration
                                                struct_ast_node.lhs = Some(struct_declaration_ast_node);

                                                self.ast_stack.push(struct_ast_node.id);

                                                node_map.insert(struct_ast_node.id, struct_ast_node);
                                            }
                                        }

                                        // 109; struct_or_union_specifier;struct_or_union;OPENING_CURLY_BRACKET;struct_declaration_list;CLOSING_CURLY_BRACKET
                                        109 => {
                                            todo!();
                                        }

                                        // 110; struct_or_union_specifier -> struct_or_union IDENTIFIER
                                        110 => {

                                            // DEBUG
                                            // self.print_ast_stack(node_map);

                                            // retrieve terminal IDENTIFIER
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // println!("[Parser::consume()] [108] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                                // println!("");
                                            }

                                            // println!("IDENTIFIER: value: '{}'", value);

                                            // let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            // let debug_node = DebugNode::new(debug_node_id, format!("primary_expression '{}'\n", value));
                                            // debug_node_stack.push(debug_node);
                                            // string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, format!("primary_expression '{}'", value)).as_str());

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_or_union_specifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_or_union_specifier")).as_str());

                                            // IDENTIFIER
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // struct_or_union
                                            // take old node from stack
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // add node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING
                                            //

                                            if self.is_typedef_active() {

                                                // the parser has reduced the TYPEDEF keyword earlier.
                                                // This means the next token after Rule 96: type_specifier -> SHORT
                                                // must now return a TYPE_NAME token from the lexer in order
                                                // to satisfy the grammar rule which explicitly contains
                                                // a TYPE_NAME token!
                                                self.lexer_produce_type_name = true;
                                            }

                                            self.last_source_type = value.clone();

                                            //
                                            // AST - struct_or_union_specifier -> struct_or_union IDENTIFIER
                                            //

                                            // example: struct Person p1;

                                            if self.construct_ast {

                                                let type_ast_node_id = self.ast_stack_pop().unwrap();

                                                // println!("{:?}", type_ast_node_id);

                                                let mut identifier_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                identifier_ast_node.node_type = AstNodeType::Identifier;
                                                identifier_ast_node.string_val = value.clone();
                                                identifier_ast_node.file = file.clone();
                                                identifier_ast_node.line = line;

                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::Structure;
                                                data_type_ast_node.lhs = Some(type_ast_node_id);
                                                data_type_ast_node.rhs = Some(identifier_ast_node.id);
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                self.ast_stack.push(data_type_ast_node.id);

                                                node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                            }
                                        }

                                        // struct_or_union_specifier -> struct_or_union TYPE_NAME
                                        // 111;struct_or_union_specifier;struct_or_union;TYPE_NAME
                                        111 => {

                                            // DEBUG
                                            // self.print_ast_stack(node_map);

                                            // retrieve terminal IDENTIFIER
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // DEBUG
                                                if debug {
                                                    println!("[Parser::consume()] [109] TerminalValue: '{}'", terminal_rev.clone().unwrap().data);
                                                    println!("");
                                                }
                                            }

                                            // println!("IDENTIFIER: value: '{}'", value);

                                            // let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            // let debug_node = DebugNode::new(debug_node_id, format!("primary_expression '{}'\n", value));
                                            // debug_node_stack.push(debug_node);
                                            // string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, format!("primary_expression '{}'", value)).as_str());

                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_or_union_specifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_or_union_specifier")).as_str());

                                            // TYPE_NAME
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // struct_or_union
                                            // take old node from stack
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // push new node onto the stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // TYPEDEF HANDLING
                                            //

                                            if self.is_typedef_active() {

                                                // the parser has reduced the TYPEDEF keyword earlier.
                                                // This means the next token after Rule 96: type_specifier -> SHORT
                                                // must now return a TYPE_NAME token from the lexer in order
                                                // to satisfy the grammar rule which explicitly contains
                                                // a TYPE_NAME token!
                                                self.lexer_produce_type_name = true;
                                            }

                                            self.last_source_type = value.clone();

                                            //
                                            // AST - struct_or_union_specifier -> struct_or_union IDENTIFIER
                                            //

                                            // example: struct Person p1;

                                            if self.construct_ast {

                                                let type_ast_node_id = self.ast_stack_pop().unwrap();

                                                // println!("{:?}", type_ast_node_id);

                                                let mut identifier_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                identifier_ast_node.node_type = AstNodeType::Identifier;
                                                identifier_ast_node.string_val = value.clone();
                                                identifier_ast_node.file = file.clone();
                                                identifier_ast_node.line = line;

                                                let mut data_type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                data_type_ast_node.node_type = AstNodeType::Structure;
                                                data_type_ast_node.lhs = Some(type_ast_node_id);
                                                data_type_ast_node.rhs = Some(identifier_ast_node.id);
                                                // data_type_ast_node.analyzed_data_type = DataType::DataTypeStruct();
                                                // data_type_ast_node.string_val = String::from("OmegaPepega!");
                                                data_type_ast_node.string_val = value;
                                                data_type_ast_node.file = file.clone();
                                                data_type_ast_node.line = line;

                                                self.ast_stack.push(data_type_ast_node.id);

                                                node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);
                                            }

                                        }

                                        // struct_or_union -> STRUCT
                                        112 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_or_union"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_or_union")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("STRUCT"));
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", type_node_id, type_node_id, found_rule.original_id, String::from("STRUCT")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - struct_or_union -> STRUCT
                                            //

                                            if self.construct_ast {

                                                let mut struct_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                struct_ast_node.node_type = AstNodeType::DataType;
                                                struct_ast_node.string_val = String::from("STRUCT");
                                                struct_ast_node.file = file.clone();
                                                struct_ast_node.line = line;

                                                self.ast_stack.push(struct_ast_node.id);

                                                node_map.insert(struct_ast_node.id, struct_ast_node);
                                            }
                                        }

                                        // 113;struct_or_union;UNION
                                        // 111 => {
                                        // }
                                        113 => {
                                            todo!();
                                        }

                                        // struct_declaration_list -> struct_declaration_list struct_declaration
                                        114 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_declaration_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_declaration_list")).as_str());

                                            // struct_declaration_list
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // struct_declaration
                                            // take old node from stack
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // struct_declaration_list -> struct_declaration
                                        115 => {
                                            self.node_to_node("struct_declaration_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // struct_declaration -> specifier_qualifier_list struct_declarator_list SEMICOLON
                                        //
                                        // This is a member declaration within a struct.
                                        //
                                        // e.g. unsigned int x;
                                        // e.g. signed int y;
                                        // e.g. int z;
                                        // e.g. const char x;
                                        // e.g. struct node *next; // pointer to struct node
                                        116 => {

                                            //
                                            // LHS
                                            //

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("struct_declaration"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("struct_declaration")).as_str());

                                            //
                                            // RHS
                                            //

                                            // take old node from stack - specifier_qualifier_list
                                            let field_type_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, field_type_node.id).as_str());

                                            // take old node from stack - struct_declarator_list
                                            let field_identifier_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, field_identifier_node.id).as_str());

                                            // TODO: SEMICOLON

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - Rule: 115 - struct_declaration -> specifier_qualifier_list struct_declarator_list SEMICOLON
                                            //
                                            // This is a member declaration within a struct.
                                            //
                                            // e.g. unsigned int x;
                                            // e.g. signed int y;
                                            // e.g. int z;
                                            // e.g. char* c_ptr;
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                // new node, a new member inside the struct definition
                                                let mut member_declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                member_declaration_ast_node.node_type = AstNodeType::MemberDeclaration;
                                                member_declaration_ast_node.file = file.clone();
                                                member_declaration_ast_node.line = line;
                                                // member_declaration_ast_node.string_val = String::from("OmegaPepega!");

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                // RHS - member name
                                                // LHS - assign datatype to new struct_member object

                                                // check if the first node is a pointer node
                                                if let Some(ast_node_id) = self.ast_stack_pop() {

                                                    let mut ast_node = node_map.get(&ast_node_id).unwrap().clone();
                                                    match ast_node.node_type {

                                                        AstNodeType::Pointer => {

                                                            // DEBUG
                                                            if debug {
                                                                println!("pointer! {:?}", ast_node);
                                                                println!("pointer! NAME: '{:?}'", ast_node.string_val);
                                                            }

                                                            //member_declaration_ast_node.lhs = Some(ast_node_id);
                                                            //member_declaration_ast_node.rhs = Some(ast_node_id);

                                                            // type of new member
                                                            let type_ast_node_id = self.ast_stack_pop().unwrap();
                                                            let type_ast_node = node_map.get(&type_ast_node_id).unwrap();

                                                            // DEBUG
                                                            if debug {
                                                                println!("[Parser][Rule 116] type_ast_node_id: {}, {:?}", type_ast_node_id, type_ast_node);
                                                                println!("[Parser][Rule 116] type_ast_node: '{}'", &type_ast_node.string_val);
                                                                println!("[Parser][Rule 116] type_ast_node.node_type: '{:?}'", &type_ast_node.node_type);
                                                            }

                                                            // add the type the pointer points to
                                                            // It can be a
                                                            // - struct
                                                            // - [const] int, long, float, double, ...

                                                            match type_ast_node.node_type {

                                                                AstNodeType::Structure => {

                                                                    // this is for pointers to structs as members of a struct
                                                                    // This happens when building linked lists using structs
                                                                    // where the struct has a pointer to itself
                                                                    //
                                                                    // struct listnode
                                                                    // {
                                                                    //     int a;
                                                                    //     int *a;
                                                                    //     struct listnode *next;
                                                                    // };

                                                                    // LHS
                                                                    let lhs_type_name_ast_node_id = type_ast_node.lhs.unwrap();
                                                                    let lhs_type_name_ast_node = node_map.get(&lhs_type_name_ast_node_id).unwrap();
                                                                    if debug {
                                                                        println!("LHS: {:?}", lhs_type_name_ast_node);
                                                                    }

                                                                    // RHS
                                                                    let rhs_type_name_ast_node_id = type_ast_node.rhs.unwrap();
                                                                    let rhs_type_name_ast_node = node_map.get(&rhs_type_name_ast_node_id).unwrap();
                                                                    // DEBUG
                                                                    if debug {
                                                                        println!("RHS: {:?}", rhs_type_name_ast_node);
                                                                    }

                                                                    let mut struct_decl = StructDecl::new();
                                                                    struct_decl.tag = String::from(rhs_type_name_ast_node.string_val.clone());

                                                                    let data_type = DataType::DataTypeStruct(struct_decl);
                                                                    let data_type_ptr = DataType::DataTypePointer(Box::new(data_type));
                                                                    // DEBUG
                                                                    if debug {
                                                                        println!("[parser][Rule 116] ast_node.id: {}, data_type: {:?}", ast_node.id, data_type_ptr);
                                                                    }
                                                                    ast_node.set_analyzed_data_type(data_type_ptr.clone());

                                                                    let mut identifier_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                                    identifier_ast_node.node_type = AstNodeType::Identifier;
                                                                    identifier_ast_node.string_val = ast_node.string_val.clone();
                                                                    identifier_ast_node.file = file.clone();
                                                                    identifier_ast_node.line = line;

                                                                    let mut type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                                    type_ast_node.node_type = AstNodeType::Pointer;
                                                                    type_ast_node.string_val = rhs_type_name_ast_node.string_val.clone();
                                                                    type_ast_node.file = file.clone();
                                                                    type_ast_node.line = line;
                                                                    type_ast_node.set_analyzed_data_type(data_type_ptr.clone());

                                                                    member_declaration_ast_node.lhs = Some(type_ast_node.id);
                                                                    member_declaration_ast_node.rhs = Some(identifier_ast_node.id);
                                                                    member_declaration_ast_node.set_analyzed_data_type(data_type_ptr.clone());

                                                                    // // update node
                                                                    // node_map.insert(member_declaration_ast_node.id, member_declaration_ast_node);

                                                                    node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                                    node_map.insert(type_ast_node.id, type_ast_node);
                                                                }

                                                                AstNodeType::MemberTypeDeclaration => {

                                                                    // DEBUG
                                                                    // self.print_ast_stack(node_map);

                                                                    // struct options {
                                                                    //     const char *filename;       /* filename of the input file             */
                                                                    //     const char *output_file;    /* where to store the output              */
                                                                    // } opt;

                                                                    // // LHS
                                                                    // let type_name_ast_node_id = type_ast_node.lhs.unwrap();
                                                                    // let type_name_ast_node = node_map.get(&type_name_ast_node_id).unwrap();
                                                                    // println!("{:?}", type_name_ast_node);

                                                                    // // RHS
                                                                    // let type_name_ast_node_id = type_ast_node.rhs.unwrap();
                                                                    // let type_name_ast_node = node_map.get(&type_name_ast_node_id).unwrap();
                                                                    // println!("{:?}", type_name_ast_node);

                                                                    let data_type = DataType::DataTypeFloat;
                                                                    ast_node.set_analyzed_data_type(data_type.clone());

                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                    member_declaration_ast_node.set_analyzed_data_type(data_type.clone());
                                                                }

                                                                _ => {

                                                                    // this is for normal fields

                                                                    // println!("{:?}", type_ast_node);

                                                                    let string_val = type_ast_node.string_val.as_str();

                                                                    // DEBUG
                                                                    if debug {
                                                                        println!("[parser][Rule 116] string_val (inner type name): '{:?}'", string_val);
                                                                    }
                                                                    let inner_data_type = DataType::from_str(string_val).expect("Error 2");

                                                                    let pointer_data_type = DataType::DataTypePointer(Box::new(inner_data_type));
                                                                    ast_node.set_analyzed_data_type(pointer_data_type.clone());

                                                                    member_declaration_ast_node.set_analyzed_data_type(pointer_data_type.clone());

                                                                    let mut identifier_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                                    identifier_ast_node.node_type = AstNodeType::Identifier;
                                                                    identifier_ast_node.string_val = ast_node.string_val.clone();
                                                                    identifier_ast_node.file = file.clone();
                                                                    identifier_ast_node.line = line;

                                                                    let mut type_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                                    type_ast_node.node_type = AstNodeType::Pointer;
                                                                    type_ast_node.string_val = string_val.to_string();
                                                                    type_ast_node.file = file.clone();
                                                                    type_ast_node.line = line;
                                                                    type_ast_node.set_analyzed_data_type(pointer_data_type.clone());

                                                                    member_declaration_ast_node.lhs = Some(type_ast_node.id);
                                                                    member_declaration_ast_node.rhs = Some(identifier_ast_node.id);

                                                                    // // update node
                                                                    // node_map.insert(member_declaration_ast_node.id, member_declaration_ast_node);

                                                                    node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                                    node_map.insert(type_ast_node.id, type_ast_node);

                                                                }
                                                            }

                                                            node_map.insert(ast_node_id, ast_node);
                                                        }
                                                        _ => {

                                                            // DEBUG
                                                            if debug {
                                                                self.print_ast_stack(node_map);
                                                            }

                                                            // name of new member
                                                            let identifier_ast_node_id = ast_node_id;
                                                            let identifier_ast_node = ast_node;

                                                            // DEBUG
                                                            if debug {
                                                                println!("identifier_ast_node: '{:?}'", identifier_ast_node);
                                                                println!("identifier_ast_node.string_val: '{}'", &identifier_ast_node.string_val);
                                                            }

                                                            member_declaration_ast_node.rhs = Some(identifier_ast_node_id);

                                                            // DEBUG
                                                            if debug {
                                                                self.print_ast_stack(node_map);
                                                            }

                                                            // type of new member
                                                            let type_ast_node_id = self.ast_stack_pop().unwrap();
                                                            let type_ast_node = node_map.get(&type_ast_node_id).unwrap();

                                                            // DEBUG
                                                            if debug {
                                                                println!("type_ast_node: '{:?}'", &type_ast_node);
                                                                println!("type_ast_node.string_val: '{}'", &type_ast_node.string_val);
                                                                println!("type_ast_node.node_type: '{:?}'", &type_ast_node.node_type);
                                                            }

                                                            // DEBUG
                                                            // self.print_ast_stack(node_map);

                                                            match type_ast_node.node_type {
                                                                AstNodeType::MemberTypeDeclaration => {
                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                }
                                                                AstNodeType::DataType => {
                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                }
                                                                AstNodeType::Array => {
                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                }
                                                                AstNodeType::TypeSpecifier(_) => {
                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                }
                                                                AstNodeType::Structure => {
                                                                    member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                }
                                                                // AstNodeType::StructureDeclaration => {
                                                                //     member_declaration_ast_node.lhs = Some(type_ast_node_id);
                                                                // }
                                                                _ => {
                                                                    panic!("[PARSER::Rule 116][ERR] Unexpected: AstNodeType: '{:?}' in AstNode: {:?}",
                                                                        type_ast_node.node_type, type_ast_node);
                                                                }
                                                            }
                                                        }
                                                    }
                                                }

                                                self.struct_field_counter = self.struct_field_counter + 1;

                                                // DEBUG
                                                if debug {
                                                    println!("{:?}", member_declaration_ast_node);
                                                }

                                                self.ast_stack.push(member_declaration_ast_node.id);

                                                node_map.insert(member_declaration_ast_node.id, member_declaration_ast_node);
                                            }
                                        }

                                        // 117;specifier_qualifier_list;type_specifier;specifier_qualifier_list
                                        // specifier_qualifier_list -> type_specifier specifier_qualifier_list
                                        117 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("specifier_qualifier_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("specifier_qualifier_list")).as_str());

                                            //
                                            // RHS - specifier_qualifier_list
                                            //

                                            // take old node from stack - specifier_qualifier_list
                                            let specifier_qualifier_list_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, specifier_qualifier_list_node.id).as_str());

                                            //
                                            // LHS - type_specifier
                                            //

                                            // take old node from stack - type_specifier
                                            let type_specifier_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_specifier_node.id).as_str());

                                            // TODO: SEMICOLON

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - specifier_qualifier_list -> type_specifier specifier_qualifier_list
                                            //
                                            // This is a member declaration within a struct.
                                            //
                                            // e.g. unsigned int
                                            // e.g. signed int
                                            //

                                            if self.construct_ast {

                                                let lhs_ast_node_id = self.ast_stack_pop().unwrap();
                                                let rhs_ast_node_id = self.ast_stack_pop().unwrap();

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::MemberTypeDeclaration;
                                                ast_node.lhs = Some(lhs_ast_node_id);
                                                ast_node.rhs = Some(rhs_ast_node_id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // specifier_qualifier_list -> type_specifier
                                        118 => {
                                            self.node_to_node("specifier_qualifier_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 119;specifier_qualifier_list;type_qualifier;specifier_qualifier_list
                                        119 => {

                                            // Examples:
                                            // const char *filename;

                                            // For
                                            // char *filename;
                                            // (without qualifier const)
                                            // the Rule 118 is executed!

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("specifier_qualifier_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("specifier_qualifier_list")).as_str());

                                            //
                                            // RHS - specifier_qualifier_list
                                            //

                                            // take old node from stack - specifier_qualifier_list
                                            let specifier_qualifier_list_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, specifier_qualifier_list_node.id).as_str());

                                            //
                                            // LHS - type_qualifier (const, ...)
                                            //

                                            // take old node from stack - type_qualifier
                                            let type_qualifier_node: DebugNode = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer.
                                            // e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_qualifier_node.id).as_str());

                                            // TODO: SEMICOLON

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - specifier_qualifier_list -> type_specifier specifier_qualifier_list
                                            //
                                            // This is a member declaration within a struct.
                                            //
                                            // e.g. unsigned int
                                            // e.g. signed int
                                            // e.g. const char *filename ;
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                // LHS - DataType
                                                let lhs_ast_node_id = self.ast_stack_pop().unwrap();
                                                let mut data_type_ast_node = node_map.get(&lhs_ast_node_id).unwrap().clone();

                                                // RHS - Qualifier (const, ...)
                                                let rhs_ast_node_id = self.ast_stack_pop().unwrap();

                                                // // DEBUG
                                                // println!("{}", lhs_ast_node_id);
                                                // println!("{}", rhs_ast_node_id);

                                                let qualifier_ast_node = node_map.get(&rhs_ast_node_id).unwrap();

                                                // DEBUG
                                                if debug {
                                                    println!("qualifier_ast_node: {:?}", &qualifier_ast_node);
                                                }

                                                if qualifier_ast_node.string_val == "CONST" {
                                                    data_type_ast_node.is_const = true;
                                                } else {
                                                    todo!("Handle case!");
                                                }

                                                data_type_ast_node.is_const = true;
                                                node_map.insert(data_type_ast_node.id, data_type_ast_node);

                                                // instead of adding a new node to the stack,
                                                // retrieve the MemberTypeDeclaration node from the stack
                                                // which is already there and just set the qualifier flag
                                                // then place the same node back to the stack.
                                                // This unifies rule 116 for two cases which are
                                                // qualifier present (const, ...) and qualifier not present.

                                                /*
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::MemberTypeDeclaration;
                                                ast_node.lhs = Some(lhs_ast_node_id);
                                                ast_node.rhs = Some(rhs_ast_node_id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                                */

                                                self.ast_stack.push(lhs_ast_node_id);
                                            }
                                        }

                                        // 120;specifier_qualifier_list;type_qualifier
                                        120 => {
                                            todo!();
                                        }

                                        // 121;struct_declarator_list;struct_declarator
                                        // struct_declarator_list -> struct_declarator
                                        121 => {
                                            self.node_to_node("struct_declarator_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 122;struct_declarator_list;struct_declarator_list;COMMA;struct_declarator
                                        122 => {
                                            todo!();
                                        }

                                        // struct_declarator -> declarator
                                        123 => {
                                            self.node_to_node("struct_declarator", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 124;struct_declarator;COLON;constant_expression
                                        124 => {
                                            todo!();
                                        }

                                        // 125;struct_declarator;declarator;COLON;constant_expression
                                        125 => {
                                            todo!();
                                        }

                                        // 126;enum_specifier;ENUM;OPENING_CURLY_BRACKET;enumerator_list;CLOSING_CURLY_BRACKET
                                        126 => {

                                            // definition of anonymous enum (options can only be used as constants)

                                            self.automatic_enum_index = 0;

                                            // enum_specifier
                                            let enum_specifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let enum_specifier_node = DebugNode::new(enum_specifier_node_id, String::from("enum_specifier"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n",
                                                enum_specifier_node_id, enum_specifier_node_id, found_rule.original_id, String::from("enum_specifier")).as_str());

                                            let enumerator_list_debug_node = debug_node_stack.pop().unwrap();

                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", enum_specifier_node_id, enumerator_list_debug_node.id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(enum_specifier_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {
                                                // enum parsing, places or leaves no AST nodes on the stack
                                            }
                                        }

                                        // 127;enum_specifier;ENUM;IDENTIFIER;OPENING_CURLY_BRACKET;enumerator_list;CLOSING_CURLY_BRACKET
                                        127 => {

                                            // declaration of named enum. Variables of this type can be declared.
                                            // Internally converted to int (4 byte on x64)

                                            self.automatic_enum_index = 0;

                                            // IDENTIFIER
                                            let mut enum_identifier = String::from("");
                                            let mut index = 0;
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                enum_identifier = terminal_rev.clone().unwrap().data;

                                                // DEBUG
                                                //println!("[Rule:125] value: '{}'", value);

                                                if index == 1 {
                                                    break;
                                                }

                                                index = index + 1;
                                            }

                                            // DEBUG
                                            //println!("[Rule:125] enum_identifier: '{}'", enum_identifier);

                                            // enum_specifier
                                            let enum_specifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let enum_specifier_node = DebugNode::new(enum_specifier_node_id, String::from("enum_specifier"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n",
                                                enum_specifier_node_id, enum_specifier_node_id, found_rule.original_id, String::from("enum_specifier")).as_str());

                                            let enumerator_list_debug_node = debug_node_stack.pop().unwrap();

                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", enum_specifier_node_id, enumerator_list_debug_node.id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(enum_specifier_node);

                                            //
                                            // TYPE SYSTEM
                                            //

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {
                                                // enum parsing, places or leaves no AST nodes on the stack

                                                //
                                                // create AST node for the type of the declared variable
                                                //

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::EnumDeclaration;
                                                ast_node.string_val = enum_identifier.clone();
                                                // enum-enum
                                                ast_node.set_analyzed_data_type(DataType::DataTypeEnum(enum_identifier.clone()));
                                                //ast_node.set_analyzed_data_type(DataType::DataTypeInt);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 128;enum_specifier;ENUM;IDENTIFIER
                                        // enum_specifier -> <ENUM> <IDENTIFIER>
                                        128 => {

                                            // a variable of type enum <enum-name> is created

                                            // println!("[Rule 126]");

                                            // IDENTIFIER
                                            let mut value = String::from("");
                                            let mut index = 0;
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                                // DEBUG
                                                // println!("value: '{}'", value);
                                                if index == 1 {
                                                    break;
                                                }
                                                index = index + 1;
                                            }

                                            let enum_specifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let enum_specifier_node = DebugNode::new(enum_specifier_node_id, String::from("enum_specifier"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n",
                                                enum_specifier_node_id, enum_specifier_node_id, found_rule.original_id, String::from("enum_specifier")).as_str());

                                            // IDENTIFIER
                                            // println!("IDENTIFIER: '{}'", value);
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, value.clone());
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n",
                                                identifier_node_id, identifier_node_id, value.clone()).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?} [label=\"enum-definition-name\"]\n",
                                                enum_specifier_node_id, identifier_node_id).as_str());

                                            // enum_specifier (enum keyword)
                                            let enum_keyword_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let enum_keyword_node = DebugNode::new(identifier_node_id, String::from(value.clone()));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", enum_keyword_node_id, enum_keyword_node_id, String::from("enum")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?} [label=\"enum-keyword\"]\n",
                                                enum_specifier_node_id, enum_keyword_node_id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(enum_specifier_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                // the literal numbers are parsed and placed on the AST stack
                                                // For parsing enums, erase the ASTnodes for literals
                                                // self.ast_stack_pop();

                                                //
                                                // create AST node for the type of the declared variable
                                                //

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::DataType;

                                                // enum-enum
                                                //ast_node.set_analyzed_data_type(DataType::DataTypeEnum(value.clone()));
                                                ast_node.string_val = value.clone();

                                                ast_node.set_analyzed_data_type(DataType::DataTypeInt);
                                                ast_node.string_val = String::from("uint");

                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 129;enumerator_list;enumerator
                                        129 => {

                                            self.node_to_node("enumerator_list", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // enum parsing, places or leaves no AST nodes on the stack


                                                // for i in 0..reverse.len() {
                                                //     //string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                                //     let member_declaration_ast_node_id = reverse.get(counter-i-1).unwrap();
                                                //     enumerator_list_node.block_items.push(member_declaration_ast_node_id.clone());
                                                // }

                                            }
                                        }

                                        // 130;enumerator_list;enumerator_list;COMMA;enumerator
                                        130 => {

                                            // enumerator_list
                                            let enumerator_list_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let enumerator_list_node = DebugNode::new(enumerator_list_node_id, String::from("enumerator_list"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n",
                                                enumerator_list_node_id, enumerator_list_node_id, found_rule.original_id, String::from("enumerator_list")).as_str());

                                            let old_enumerator_list_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", enumerator_list_node_id, old_enumerator_list_node.id).as_str());

                                            let old_enumerator_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", enumerator_list_node_id, old_enumerator_node.id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(enumerator_list_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {
                                                // enum parsing, places or leaves no AST nodes on the stack
                                            }
                                        }

                                        // 131;enumerator;IDENTIFIER
                                        131 => {

                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // DEBUG
                                                // println!("value: '{}'", value);
                                                break;
                                            }

                                            // enumerator
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("enumerator"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("enumerator")).as_str());

                                            // IDENTIFIER
                                            // println!("IDENTIFIER: '{}'", value);
                                            // IDENTIFIER
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, String::from(value.clone()));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", identifier_node_id, identifier_node_id, String::from(value.clone())).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?} [label=\"LHS enum-option-name\"]\n", debug_node_id, identifier_node_id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // the literal numbers are parsed and placed on the AST stack
                                                // For parsing enums, erase the ASTnodes for literals
                                                self.ast_stack_pop();

                                                //
                                                // SYMBOL_TABLE
                                                //

                                                // insert enum option into the symbol table
                                                let mut symbol_table_entry: SymbolTableEntry = SymbolTableEntry::new();
                                                symbol_table_entry.name = value.clone();
                                                symbol_table_entry.initial_name = value.clone();
                                                symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Variable;
                                                symbol_table_entry.data_type = DataType::DataTypeInt.clone();
                                                symbol_table_entry.parameter_count = 0usize;
                                                symbol_table_entry.has_body = false;
                                                symbol_table_entry.is_array = false;
                                                symbol_table_entry.is_pointer = false;
                                                symbol_table_entry.is_const = true;
                                                symbol_table_entry.initial_value = self.automatic_enum_index;

                                                assert_ne!(symbol_table_entry.data_type, DataType::DataTypeUnknown);
                                                self.symbol_table.borrow_mut().insert(value.clone(), symbol_table_entry);

                                                self.automatic_enum_index = self.automatic_enum_index + 1;
                                            }
                                        }

                                        // 132;enumerator;IDENTIFIER;EQUALS_SIGN;constant_expression
                                        132 => {

                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;

                                                // DEBUG
                                                // println!("value: '{}'", value);
                                                break;
                                            }

                                            // let old_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("old_debug_node: {:?}", old_debug_node);

                                            // enumerator
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("enumerator"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("enumerator")).as_str());

                                            // IDENTIFIER
                                            // println!("IDENTIFIER: '{}'", value);
                                            // IDENTIFIER
                                            let identifier_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let identifier_node = DebugNode::new(identifier_node_id, String::from(value.clone()));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", identifier_node_id, identifier_node_id, String::from(value.clone())).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?} [label=\"LHS enum-option-name\"]\n", debug_node_id, identifier_node_id).as_str());

                                            // EQUALS_SIGN
                                            // println!("EQUALS_SIGN: '{}'", value);

                                            // constant_expression
                                            // take old node from stack - constant_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(debug_node);

                                            //println!("old_debug_node.label: '{}'", old_debug_node.label);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // the literal numbers are parsed and placed on the AST stack

                                                let literal_ast_node_id = self.ast_stack_pop().unwrap();

                                                // DEBUG
                                                if debug {
                                                    println!("[PARSER] literal_ast_node_id: {:?}", literal_ast_node_id);
                                                }

                                                let literal_ast_node = node_map.get(&literal_ast_node_id).unwrap();

                                                // DEBUG
                                                if debug {
                                                    println!("[PARSER] literal_ast_node: {:?}", literal_ast_node);
                                                    println!("[PARSER] literal_ast_node: string_val: '{:?}'", literal_ast_node.string_val);
                                                }

                                                //
                                                // SYMBOL_TABLE
                                                //

                                                // insert param into the symbol table
                                                let mut symbol_table_entry: SymbolTableEntry = SymbolTableEntry::new();
                                                symbol_table_entry.name = value.clone();
                                                symbol_table_entry.initial_name = value.clone();
                                                symbol_table_entry.symbol_table_entry_type = SymbolTableEntryType::Variable;
                                                symbol_table_entry.data_type = DataType::DataTypeInt.clone();
                                                symbol_table_entry.parameter_count = 0usize;
                                                symbol_table_entry.has_body = false;
                                                symbol_table_entry.is_array = false;
                                                symbol_table_entry.is_pointer = false;
                                                symbol_table_entry.is_const = true;
                                                symbol_table_entry.initial_value = i32::from_str_radix(&literal_ast_node.string_val, 10).expect("REASON");
                                                self.symbol_table.borrow_mut().insert(value.clone(), symbol_table_entry);
                                            }
                                        }

                                        // 133;type_qualifier -> CONST
                                        133 => {
                                            //self.node_to_node("type_qualifier", found_rule.original_id, string_buffer, debug_node_stack);

                                            // let old_debug_node = debug_node_stack.pop().unwrap();
                                            // println!("Label: {}", old_debug_node.label);

                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_qualifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_qualifier")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("CONST"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("CONST")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // place new node onto the stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                let mut const_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                const_ast_node.node_type = AstNodeType::DataType;
                                                const_ast_node.string_val = String::from("CONST");
                                                const_ast_node.file = file.clone();
                                                const_ast_node.line = line;

                                                self.ast_stack.push(const_ast_node.id);

                                                node_map.insert(const_ast_node.id, const_ast_node);
                                            }
                                        }

                                        // 134;type_qualifier -> VOLATILE
                                        134 => {
                                            //self.node_to_node("type_qualifier", found_rule.original_id, string_buffer, debug_node_stack);

                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("type_qualifier"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("type_qualifier")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("VOLATILE"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("VOLATILE")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);
                                        }

                                        // declarator -> pointer direct_declarator
                                        135 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declarator")).as_str());

                                            // take old node from stack - pointer
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - direct_declarator
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - declarator -> pointer direct_declarator
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let mut function_declaration_ast_node_id = 0;

                                                // referenced type
                                                let mut referenced_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let mut referenced_type_ast_node = node_map.get(&referenced_type_ast_node_id).unwrap();

                                                if referenced_type_ast_node.node_type == AstNodeType::FunctionDeclaration {

                                                    // res\C\samples\c_samples\function_call_8.c
                                                    // When the return type of a function is a pointer, the first
                                                    // node on the ast node stack is a function declaration
                                                    function_declaration_ast_node_id = referenced_type_ast_node_id.clone();
                                                    let function_declaration_ast_node = referenced_type_ast_node.clone();

                                                    // DEBUG
                                                    if debug {
                                                        self.print_ast_stack(node_map);
                                                    }

                                                    referenced_type_ast_node_id = self.ast_stack_pop().unwrap();

                                                    // println!("[Parser] referenced_type_ast_node_id: {}", referenced_type_ast_node_id);

                                                    referenced_type_ast_node = node_map.get(&referenced_type_ast_node_id).unwrap();

                                                    // println!("[Parser] referenced_type_ast_node: {:?}", &referenced_type_ast_node);

                                                    let mut pointer_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    pointer_ast_node.node_type = AstNodeType::Pointer;
                                                    pointer_ast_node.string_val = referenced_type_ast_node.string_val.clone();
                                                    pointer_ast_node.rhs = Some(referenced_type_ast_node.id);
                                                    pointer_ast_node.file = file.clone();
                                                    pointer_ast_node.line = line;

                                                    self.ast_stack.push(pointer_ast_node.id);
                                                    node_map.insert(pointer_ast_node.id, pointer_ast_node);

                                                    self.ast_stack.push(function_declaration_ast_node_id);

                                                } else {

                                                    let mut pointer_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    pointer_ast_node.node_type = AstNodeType::Pointer;
                                                    pointer_ast_node.string_val = referenced_type_ast_node.string_val.clone();
                                                    pointer_ast_node.rhs = Some(referenced_type_ast_node.id);
                                                    pointer_ast_node.file = file.clone();
                                                    pointer_ast_node.line = line;

                                                    self.ast_stack.push(pointer_ast_node.id);
                                                    node_map.insert(pointer_ast_node.id, pointer_ast_node);
                                                }

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                // DEBUG
                                                if debug {
                                                    println!("[Parser] done");
                                                }
                                            }
                                        }

                                        // declarator -> direct_declarator
                                        136 => {
                                            self.node_to_node("declarator", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // direct_declarator -> IDENTIFIER
                                        137 => {
                                            let mut value = String::from("");
                                            for terminal_rev in rule_reverse.iter().rev() {
                                                value = terminal_rev.clone().unwrap().data;
                                            }

                                            // // DEBUG
                                            // println!("{:?}", value);

                                            // direct_declarator
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("direct_declarator"));
                                            debug_node_stack.push(debug_node);
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("direct_declarator")).as_str());

                                            // IDENTIFIER
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from(value.clone()));
                                            string_buffer.push_str(format!("{:?} [label=\"{}| {}\"]\n", type_node_id, type_node_id, String::from(value.clone())).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            //
                                            // AST - Rule:136 direct_declarator -> IDENTIFIER
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                //self.print_ast_stack(node_map);

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Identifier;
                                                ast_node.string_val = value.clone();
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                // // DEBUG
                                                // println!("[Parser][Rule 135] {:?}", &ast_node);

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                //
                                                // TYPE-SYSTEM
                                                //
                                                /**/
                                                if self.typedef_found {
                                                    //self.process_typedef(node_map);
                                                }
                                                /**/
                                            }
                                        }

                                        // 138;direct_declarator;OPENING_BRACKET;declarator;CLOSING_BRACKET
                                        138 => {
                                            todo!();
                                        }

                                        // 139;direct_declarator;direct_declarator;OPENING_ANGULAR_BRACKET;constant_expression;CLOSING_ANGULAR_BRACKET
                                        // direct_declarator -> direct_declarator OPENING_ANGULAR_BRACKET constant_expression CLOSING_ANGULAR_BRACKET
                                        139 => {

                                            // direct_declarator
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("direct_declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("direct_declarator")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // [
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("["));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("[")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - constant_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ]
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("]"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("]")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("debug_node_id: {:?}", debug_node_id);

                                            //
                                            // AST - direct_declarator -> direct_declarator OPENING_ANGULAR_BRACKET constant_expression CLOSING_ANGULAR_BRACKET
                                            //

                                            if self.construct_ast {

                                                // array size
                                                let size_ast_node_id = self.ast_stack_pop().unwrap();

                                                // array name
                                                let identifier_ast_node_id = self.ast_stack_pop().unwrap();

                                                // array element data type
                                                let array_element_data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let array_element_data_type_ast_node = node_map.get(&array_element_data_type_ast_node_id).unwrap();

                                                let node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut array_datatype_ast_node: AstNode = AstNode::new(node_id);
                                                array_datatype_ast_node.node_type = AstNodeType::Array;
                                                // this is where the dot printer (ast_node.rs) takes the data type from
                                                array_datatype_ast_node.string_val = array_element_data_type_ast_node.string_val.clone();
                                                array_datatype_ast_node.data_type = Some(array_element_data_type_ast_node.id);
                                                array_datatype_ast_node.lhs = Some(size_ast_node_id);
                                                array_datatype_ast_node.file = file.clone();
                                                array_datatype_ast_node.line = line;

                                                // Format:
                                                // 1st pop: identifier
                                                // 2nd pop: data type of function return or variable
                                                // 3rd pop: initializer SingleInit or CompoundInit

                                                self.ast_stack.push(array_datatype_ast_node.id);
                                                self.ast_stack.push(identifier_ast_node_id);

                                                node_map.insert(array_datatype_ast_node.id, array_datatype_ast_node);
                                            }
                                        }

                                        // direct_declarator -> direct_declarator OPENING_ANGULAR_BRACKET CLOSING_ANGULAR_BRACKET
                                        140 => {

                                            // direct_declarator - create new node with node id and label
                                            let direct_declarator_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let direct_declarator_node = DebugNode::new(direct_declarator_node_id, String::from("direct_declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", direct_declarator_node_id, direct_declarator_node_id, found_rule.original_id, String::from("direct_declarator")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", direct_declarator_node_id, old_debug_node.id).as_str());

                                            // [
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("["));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("[")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", direct_declarator_node_id, comma_node.id).as_str());

                                            // ]
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("]"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("]")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", direct_declarator_node_id, comma_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(direct_declarator_node);

                                            //
                                            // AST - direct_declarator -> direct_declarator OPENING_ANGULAR_BRACKET CLOSING_ANGULAR_BRACKET
                                            //

                                            if self.construct_ast {

                                                // array name
                                                let identifier_ast_node = self.ast_stack_pop().unwrap();

                                                // array element data type
                                                let array_element_data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let array_element_data_type_ast_node = node_map.get(&array_element_data_type_ast_node_id).unwrap();

                                                let node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let mut array_datatype_ast_node: AstNode = AstNode::new(node_id);
                                                array_datatype_ast_node.node_type = AstNodeType::Array;
                                                // this is where the dot printer (ast_node.rs) takes the data type from
                                                array_datatype_ast_node.string_val = array_element_data_type_ast_node.string_val.clone();
                                                array_datatype_ast_node.data_type = Some(array_element_data_type_ast_node.id);
                                                // array_datatype_ast_node.lhs = Some(size_ast_node);
                                                array_datatype_ast_node.file = file.clone();
                                                array_datatype_ast_node.line = line;

                                                // Format:
                                                // 1st pop: identifier
                                                // 2nd pop: data type of function return or variable
                                                // 3rd pop: initializer SingleInit or CompoundInit

                                                self.ast_stack.push(array_datatype_ast_node.id);
                                                self.ast_stack.push(identifier_ast_node);

                                                node_map.insert(array_datatype_ast_node.id, array_datatype_ast_node);
                                            }
                                        }

                                        // direct_declarator -> direct_declarator OPENING_BRACKET parameter_type_list CLOSING_BRACKET
                                        141 => {

                                            // direct_declarator
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("direct_declarator"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("direct_declarator")).as_str());

                                            // take old node from stack - direct_declarator
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // (
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("(")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - parameter_type_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // )
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from(")"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from(")")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - direct_declarator -> direct_declarator OPENING_BRACKET parameter_type_list CLOSING_BRACKET
                                            //

                                            if self.construct_ast {

                                                // [direct_declarator] (138, this rule) is used in both full function definitions
                                                // and half function prototypes
                                                //
                                                // For function definitions as well as for function prototypes
                                                // the [direct_declarator] contains
                                                // - function name and paremeter list (type + name of each param)
                                                // - does not contain return type
                                                // - does not contain the body
                                                //
                                                // For full function definitions, the return type along with the body
                                                // is contained in the parent [function_definition]
                                                //
                                                // For prototypes, the return type is contained in the parent [declaration] (77).

                                                // println!("debug_node_id: {}", debug_node_id);

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let mut function_declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_declaration_ast_node.node_type = AstNodeType::FunctionDeclaration;
                                                function_declaration_ast_node.file = file.clone();
                                                function_declaration_ast_node.line = line;

                                                // Return type
                                                //
                                                //

                                                //let return_type_ast_node_id = self.ast_stack_pop().unwrap();

                                                // Parameter List - arrives in reverse order because of the order in
                                                // which the AST is processed
                                                //
                                                //

                                                if self.parameter_counter > 0 {

                                                    let mut parameters = Vec::new();
                                                    while self.parameter_counter > 0 {

                                                        let parameter_ast_node = self.ast_stack_pop().unwrap();
                                                        parameters.push(parameter_ast_node);

                                                        // one parameter is processed
                                                        self.parameter_counter = self.parameter_counter - 1;
                                                    }

                                                    // revert because parameters are captured in reverse order
                                                    let mut ps_reverse = Vec::new();
                                                    for i in 0..parameters.len() {
                                                        ps_reverse.push(parameters[parameters.len()-i-1]);
                                                    }

                                                    function_declaration_ast_node.parameters = ps_reverse;
                                                }

                                                // Function Name
                                                //
                                                //

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let identifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                // println!("identifier_ast_node_id: {}", identifier_ast_node_id);
                                                function_declaration_ast_node.function_name_ast_node = Some(identifier_ast_node_id);

                                                // Body Block
                                                //
                                                // body block does not exist for declarations (without implementation)
                                                //

                                                function_declaration_ast_node.lhs = None;

                                                // TODO
                                                function_declaration_ast_node.set_analyzed_data_type(DataType::from_str("double").unwrap());

                                                self.ast_stack.push(function_declaration_ast_node.id);

                                                node_map.insert(function_declaration_ast_node.id, function_declaration_ast_node);
                                            }
                                        }

                                        // 142;direct_declarator;direct_declarator;OPENING_BRACKET;identifier_list;CLOSING_BRACKET
                                        142 => {
                                            todo!("142;direct_declarator;direct_declarator;OPENING_BRACKET;identifier_list;CLOSING_BRACKET");
                                        }

                                        // 143;direct_declarator;direct_declarator;OPENING_BRACKET;CLOSING_BRACKET
                                        // direct_declarator -> direct_declarator OPENING_BRACKET CLOSING_BRACKET
                                        143 => {
                                            // create new node
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("direct_declarator"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("direct_declarator")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!(" {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // (
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("(")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // )
                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from(")"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from(")")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - direct_declarator -> direct_declarator OPENING_BRACKET CLOSING_BRACKET
                                            //

                                            if self.construct_ast {

                                                let identifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                let identifier_ast_node = node_map.get(&identifier_ast_node_id).unwrap();

                                                let mut function_definition_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_definition_ast_node.node_type = AstNodeType::FunctionDeclaration;
                                                function_definition_ast_node.string_val = identifier_ast_node.string_val.clone();
                                                // TODO
                                                function_definition_ast_node.set_analyzed_data_type(DataType::from_str("double").unwrap());
                                                function_definition_ast_node.file = file.clone();
                                                function_definition_ast_node.line = line;

                                                let mut function_name_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_name_ast_node.node_type = AstNodeType::Identifier;
                                                function_name_ast_node.string_val = identifier_ast_node.string_val.clone();
                                                function_name_ast_node.file = file.clone();
                                                function_name_ast_node.line = line;

                                                function_definition_ast_node.function_name_ast_node = Some(function_name_ast_node.id);

                                                // // DEBUG
                                                // println!("{:?}", &function_definition_ast_node.string_val);

                                                self.ast_stack.push(function_definition_ast_node.id);

                                                node_map.insert(function_definition_ast_node.id, function_definition_ast_node);
                                                node_map.insert(function_name_ast_node.id, function_name_ast_node);
                                            }
                                        }

                                        // pointer -> ASTERISK
                                        144 => {
                                            // push node onto stack
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("pointer"));
                                            // print node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("pointer")).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("*"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("*")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            debug_node_stack.push(debug_node);
                                        }

                                        // 145;pointer;ASTERISK;type_qualifier_list
                                        145 => {
                                            todo!();
                                        }

                                        // 146;pointer;ASTERISK;pointer
                                        146 => {
                                            todo!();
                                        }

                                        // 147;pointer;ASTERISK;type_qualifier_list;pointer
                                        147 => {
                                            todo!();
                                        }

                                        // 148;type_qualifier_list;type_qualifier
                                        148 => {
                                            todo!();
                                        }

                                        // 149;type_qualifier_list;type_qualifier_list;type_qualifier
                                        149 => {
                                            todo!();
                                        }

                                        // parameter_type_list -> parameter_list
                                        150 => {
                                            self.node_to_node("parameter_type_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 151;parameter_type_list;parameter_list;COMMA;ELLIPSIS
                                        // parameter_type_list -> parameter_list COMMA ELLIPSIS
                                        151 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("parameter_type_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("parameter_type_list")).as_str());

                                            // parameter_list
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ,
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from(","));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from(",")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // // take old node from stack
                                            // let old_debug_node = debug_node_stack.pop().unwrap();
                                            // // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            // string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            let type_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let type_node = DebugNode::new(type_node_id, String::from("ELLIPSIS"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", type_node_id, type_node_id, String::from("ELLIPSIS")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, type_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                self.parameter_counter = self.parameter_counter + 1;

                                                // // parameter name
                                                // let identifier_ast_node = self.ast_stack_pop().unwrap();

                                                // let mut identifier_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                // identifier_ast_node.node_type = AstNodeType::Identifier;

                                                // // DEBUG
                                                // // println!("{:?}", identifier_ast_node);

                                                // // parameter DataType
                                                // let data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                // let data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap();

                                                // DEBUG
                                                // println!("{:?}", data_type_ast_node);

                                                let mut variadic_parameter_declaration_ast_node: AstNode
                                                    = AstNode::new(self.get_new_ast_node_id());
                                                variadic_parameter_declaration_ast_node.node_type = AstNodeType::VariadicParameterDeclaration;
                                                variadic_parameter_declaration_ast_node.file = file.clone();
                                                variadic_parameter_declaration_ast_node.line = line;
                                                // parameter_declaration_ast_node.lhs = Some(identifier_ast_node.id);
                                                //
                                                // TYPE
                                                //
                                                // parameter_declaration_ast_node.analyzed_data_type = data_type_ast_node.analyzed_data_type.clone();
                                                // parameter_declaration_ast_node.rhs = Some(data_type_ast_node.id);

                                                self.ast_stack.push(variadic_parameter_declaration_ast_node.id);

                                                // node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                node_map.insert(variadic_parameter_declaration_ast_node.id, variadic_parameter_declaration_ast_node);
                                            }
                                        }

                                        // parameter_list -> parameter_declaration
                                        152 => {
                                            self.node_to_node("parameter_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // parameter_list -> parameter_list COMMA parameter_declaration
                                        153 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("parameter_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("parameter_list")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ,
                                            // create new node id
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from(","));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from(",")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // 154;parameter_declaration;declaration_specifiers;declarator
                                        // parameter_declaration -> declaration_specifiers declarator
                                        154 => {
                                            // parameter_declaration
                                            //
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("parameter_declaration"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} RuleId: {} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("parameter_declaration")).as_str());

                                            // declaration_specifiers
                                            //
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // declarator
                                            //
                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                self.parameter_counter = self.parameter_counter + 1;

                                                // parameter name
                                                let identifier_ast_node_id = self.ast_stack_pop().unwrap();
                                                let identifier_ast_node = node_map.get(&identifier_ast_node_id).unwrap();

                                                // DEBUG
                                                // println!("identifier_ast_node: {:?}", identifier_ast_node);

                                                // parameter DataType
                                                let data_type_ast_node_id = self.ast_stack_pop().unwrap();
                                                let data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap();

                                                // DEBUG
                                                // println!("data_type_ast_node: {:?}", data_type_ast_node);

                                                // let data_type_ast_node_id = identifier_ast_node.data_type.unwrap();
                                                // let data_type_ast_node = node_map.get(&data_type_ast_node_id).unwrap();

                                                let mut parameter_declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                parameter_declaration_ast_node.node_type = AstNodeType::ParameterDeclaration;
                                                parameter_declaration_ast_node.lhs = Some(identifier_ast_node_id);

                                                //
                                                // TYPE
                                                //

                                                // DEBUG
                                                if debug {
                                                    println!("id: {}, {:?}", data_type_ast_node.id, data_type_ast_node);
                                                }

                                                let analyzed_data_type = data_type_ast_node.get_analyzed_data_type();
                                                match identifier_ast_node.node_type {
                                                    AstNodeType::Pointer => {
                                                        let pointer_dt = DataType::DataTypePointer(Box::new(analyzed_data_type));
                                                        parameter_declaration_ast_node.set_analyzed_data_type(pointer_dt);
                                                    }
                                                    _ => {
                                                        parameter_declaration_ast_node.set_analyzed_data_type(analyzed_data_type);
                                                    }
                                                }
                                                parameter_declaration_ast_node.rhs = Some(data_type_ast_node.id);
                                                parameter_declaration_ast_node.file = file.clone();
                                                parameter_declaration_ast_node.line = line;

                                                self.ast_stack.push(parameter_declaration_ast_node.id);

                                                node_map.insert(parameter_declaration_ast_node.id, parameter_declaration_ast_node);
                                            }
                                        }

                                        // 155;parameter_declaration;declaration_specifiers;abstract_declarator
                                        155 => {
                                            todo!();
                                        }

                                        // 156;parameter_declaration;declaration_specifiers
                                        // parameter_declaration -> declaration_specifiers
                                        156 => {
                                            self.node_to_node("parameter_declaration",
                                                found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - parameter_declaration -> declaration_specifiers
                                            //

                                            if self.construct_ast {

                                                self.parameter_counter = self.parameter_counter + 1;

                                                let mut identifier_ast_node = AstNode::new(self.get_new_ast_node_id());
                                                identifier_ast_node.node_type = AstNodeType::Identifier;
                                                identifier_ast_node.string_val = String::from("Unnamed!");

                                                // parameter DataType
                                                let data_type_ast_node = self.ast_stack_pop().unwrap();

                                                let mut parameter_declaration_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                parameter_declaration_ast_node.node_type = AstNodeType::ParameterDeclaration;
                                                parameter_declaration_ast_node.lhs = Some(identifier_ast_node.id);
                                                parameter_declaration_ast_node.rhs = Some(data_type_ast_node);
                                                parameter_declaration_ast_node.file = file.clone();
                                                parameter_declaration_ast_node.line = line;

                                                self.ast_stack.push(parameter_declaration_ast_node.id);

                                                node_map.insert(identifier_ast_node.id, identifier_ast_node);
                                                node_map.insert(parameter_declaration_ast_node.id, parameter_declaration_ast_node);
                                            }
                                        }

                                        // 157;identifier_list;IDENTIFIER
                                        157 => {
                                            self.node_to_node("identifier_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 158;identifier_list;identifier_list;COMMA;IDENTIFIER
                                        158 => {
                                            todo!();
                                        }

                                        // 159;type_name;specifier_qualifier_list
                                        // type_name -> specifier_qualifier_list
                                        159 => {
                                            self.node_to_node("parameter_declaration", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // 160;type_name;specifier_qualifier_list;abstract_declarator
                                        160 => {
                                            todo!();
                                        }

                                        // 161;abstract_declarator;pointer
                                        161 => {
                                            todo!();
                                        }

                                        // 162;abstract_declarator;direct_abstract_declarator
                                        162 => {
                                            todo!();
                                        }

                                        // 163;abstract_declarator;pointer;direct_abstract_declarator
                                        163 => {
                                            todo!();
                                        }

                                        // 164;direct_abstract_declarator;OPENING_BRACKET;abstract_declarator;CLOSING_BRACKET
                                        164 => {
                                            todo!();
                                        }

                                        // 165;direct_abstract_declarator;OPENING_ANGULAR_BRACKET;CLOSING_ANGULAR_BRACKET
                                        165 => {
                                            todo!();
                                        }

                                        // 166;direct_abstract_declarator;OPENING_ANGULAR_BRACKET;constant_expression;CLOSING_ANGULAR_BRACKET
                                        166 => {
                                            todo!();
                                        }

                                        // 167;direct_abstract_declarator;direct_abstract_declarator;OPENING_ANGULAR_BRACKET;CLOSING_ANGULAR_BRACKET
                                        167 => {
                                            todo!();
                                        }

                                        // 168;direct_abstract_declarator;direct_abstract_declarator;OPENING_ANGULAR_BRACKET;constant_expression;CLOSING_ANGULAR_BRACKET
                                        168 => {
                                            todo!();
                                        }

                                        // 169;direct_abstract_declarator;OPENING_BRACKET;CLOSING_BRACKET
                                        169 => {
                                            todo!();
                                        }

                                        // 170;direct_abstract_declarator;OPENING_BRACKET;parameter_type_list;CLOSING_BRACKET
                                        170 => {
                                            todo!();
                                        }

                                        // 171;direct_abstract_declarator;direct_abstract_declarator;OPENING_BRACKET;CLOSING_BRACKET
                                        171 => {
                                            todo!();
                                        }

                                        // 172;direct_abstract_declarator;direct_abstract_declarator;OPENING_BRACKET;parameter_type_list;CLOSING_BRACKET
                                        172 => {
                                            todo!();
                                        }

                                        // initializer -> assignment_expression
                                        173 => {
                                            self.node_to_node("initializer", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - initializer -> assignment_expression
                                            //

                                            self.direct_declarator_counter = self.direct_declarator_counter + 1;
                                        }

                                        // 174;initializer;OPENING_CURLY_BRACKET;initializer_list;CLOSING_CURLY_BRACKET
                                        // initializer -> OPENING_CURLY_BRACKET initializer_list CLOSING_CURLY_BRACKET
                                        174 => {
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("initializer"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("initializer")).as_str());

                                            // {
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("{"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("{")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - initializer_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // }
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from("}"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from("}")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // 175;initializer;OPENING_CURLY_BRACKET;initializer_list;COMMA;CLOSING_CURLY_BRACKET
                                        175 => {
                                            todo!();
                                        }

                                        // initializer_list -> initializer
                                        176 => {
                                            self.node_to_node("initializer_list", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // initializer_list -> initializer COMMA initializer_list
                                        177 => {
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("initializer_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("initializer_list")).as_str());

                                            // take old node from stack - initializer
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ,
                                            // create new node with node id and label
                                            let comma_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let comma_node = DebugNode::new(comma_node_id, String::from(","));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", comma_node_id, String::from(",")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, comma_node.id).as_str());

                                            // take old node from stack - initializer_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // statement -> labeled_statement
                                        178 => {
                                            self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // statement -> compound_statement
                                        179 => {
                                            self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - statement -> compound_statement
                                            //

                                            if self.construct_ast {

                                                let compound_ast_node = self.ast_stack_pop().unwrap();

                                                let mut statement_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                statement_ast_node.node_type = AstNodeType::Statement;
                                                statement_ast_node.lhs = Some(compound_ast_node);
                                                statement_ast_node.file = file.clone();
                                                statement_ast_node.line = line;

                                                self.ast_stack.push(statement_ast_node.id);

                                                node_map.insert(statement_ast_node.id, statement_ast_node);
                                            }
                                        }

                                        // statement -> expression_statement
                                        180 => {
                                            let debug_node_id = self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);

                                            // println!("debug_node_id: {}", debug_node_id);

                                            //
                                            // AST - statement -> expression_statement
                                            //

                                            if self.construct_ast {

                                                let exp_ast_node_id = self.ast_stack_pop().unwrap();
                                                let exp_ast_node = node_map.get(&exp_ast_node_id).unwrap();
                                                // println!("{:?}", exp_ast_node);

                                                if exp_ast_node.node_type == AstNodeType::Expression {

                                                    let mut statement_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    statement_ast_node.node_type = AstNodeType::Statement;
                                                    statement_ast_node.lhs = Some(exp_ast_node_id);
                                                    statement_ast_node.file = file.clone();
                                                    statement_ast_node.line = line;

                                                    // wrap declaration into block_item
                                                    let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                    block_item_ast_node.lhs = Some(statement_ast_node.id);
                                                    block_item_ast_node.file = file.clone();
                                                    block_item_ast_node.line = line;

                                                    self.ast_stack.push(block_item_ast_node.id);

                                                    node_map.insert(statement_ast_node.id, statement_ast_node);
                                                    node_map.insert(block_item_ast_node.id, block_item_ast_node);

                                                } else {

                                                    self.ast_stack.push(exp_ast_node.id);

                                                }
                                            }
                                        }

                                        // statement -> selection_statement
                                        181 => {
                                            self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST - statement -> selection_statement
                                            //

                                            if self.construct_ast {

                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                // statement
                                                let mut statement_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                statement_ast_node.node_type = AstNodeType::Statement;
                                                statement_ast_node.lhs = Some(lhs_ast_node);
                                                statement_ast_node.file = file.clone();
                                                statement_ast_node.line = line;

                                                self.ast_stack.push(statement_ast_node.id);

                                                node_map.insert(statement_ast_node.id, statement_ast_node);
                                            }
                                        }

                                        // statement -> iteration_statement
                                        182 => {
                                            self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // statement -> jump_statement
                                        183 => {
                                            let debug_node_id = self.node_to_node("statement", found_rule.original_id, string_buffer, debug_node_stack);

                                            // println!("debug_node_id: {}", debug_node_id);

                                            //
                                            // AST - statement -> jump_statement
                                            //

                                            if self.construct_ast {

                                                let lhs_ast_node = self.ast_stack_pop().unwrap();

                                                // statement
                                                let mut statement_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                statement_ast_node.node_type = AstNodeType::Statement;
                                                statement_ast_node.lhs = Some(lhs_ast_node);
                                                statement_ast_node.file = file.clone();
                                                statement_ast_node.line = line;

                                                self.ast_stack.push(statement_ast_node.id);

                                                node_map.insert(statement_ast_node.id, statement_ast_node);
                                            }
                                        }

                                        // 184;labeled_statement;IDENTIFIER;COLON;statement
                                        184 => {
                                            todo!();
                                        }

                                        // 185;labeled_statement;CASE;constant_expression;COLON;statement
                                        // labeled_statement -> CASE constant_expression COLON statement
                                        185 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("labeled_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("labeled_statement")).as_str());

                                            // CASE
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("case"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("case")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack - constant_expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // COLON
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(":"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from(":")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack - statement
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST node - labeled_statement -> CASE constant_expression COLON statement
                                            //

                                            if self.construct_ast {

                                                if self.child_counter > 0 {
                                                    panic!("CASE child_counter {}", self.child_counter);
                                                }

                                                // take the statement that this case contains from the stack
                                                let body_ast_node = self.ast_stack_pop().unwrap();

                                                // take the expression or constant that acts as differentiator for this case from the stack
                                                let differentiator_ast_node = self.ast_stack_pop().unwrap();

                                                // case node
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Case;
                                                ast_node.block_items.push(body_ast_node);
                                                ast_node.expression = Some(differentiator_ast_node);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // labeled_statement -> DEFAULT COLON statement
                                        186 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("labeled_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("labeled_statement")).as_str());

                                            // DEFAULT
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("default"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("default")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // COLON
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(":"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from(":")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST node - labeled_statement -> DEFAULT COLON statement
                                            //

                                            if self.construct_ast {

                                                let body_ast_node = self.ast_stack_pop().unwrap();

                                                // loop {
                                                //     let temp_node = self.ast_stack_pop().unwrap();
                                                //     if temp_node.node_type == AstNodeType::EmptyStatement {
                                                //         break;
                                                //     }
                                                // }

                                                // default node
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Default;
                                                ast_node.block_items.push(body_ast_node);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // compound_statement -> OPENING_CURLY_BRACKET declaration_or_statement_list CLOSING_CURLY_BRACKET
                                        187 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);

                                            //println!("{} Rule 187", debug_node_id);

                                            let debug_node = DebugNode::new(debug_node_id, String::from("compound_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("compound_statement")).as_str());

                                            // take old node from stack - declaration_or_statement_list
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - compound_statement -> declaration_or_statement_list
                                            // AST - compound_statement -> OPENING_CURLY_BRACKET declaration_or_statement_list CLOSING_CURLY_BRACKET
                                            //

                                            if self.construct_ast {

                                                // println!("debug_node_id: {}", debug_node_id);

                                                // create a block since a compound AST node needs to have a block
                                                let mut block_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                block_ast_node.node_type = AstNodeType::Block;
                                                block_ast_node.file = file.clone();
                                                block_ast_node.line = line;

                                                // DEBUG
                                                // self.print_ast_stack(node_map);

                                                // take all Statements, Declarations or BlockItem nodes and insert them into the block
                                                while self.child_counter > 0 {

                                                    self.decrement_child_counter();

                                                    let body_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let body_ast_node = node_map.get(&body_ast_node_id).unwrap();
                                                    match body_ast_node.node_type {

                                                        AstNodeType::Declaration | AstNodeType::Statement => {
                                                            let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                            block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                            block_item_ast_node.lhs = Some(body_ast_node.id);
                                                            block_item_ast_node.file = file.clone();
                                                            block_item_ast_node.line = line;

                                                            block_ast_node.block_items.push(block_item_ast_node.id);

                                                            node_map.insert(block_item_ast_node.id, block_item_ast_node);
                                                        }

                                                        _ => {
                                                            // println!("{:?}", body_ast_node);
                                                            // self.ast_stack.push(body_ast_node);
                                                            block_ast_node.block_items.push(body_ast_node.id);
                                                        }
                                                    }
                                                }

                                                // println!("[Parser] ASTNode: {:?}", block_ast_node);

                                                // create compound AST node - insert block
                                                let mut compound_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                compound_ast_node.node_type = AstNodeType::Compound;
                                                compound_ast_node.lhs = Some(block_ast_node.id);
                                                compound_ast_node.file = file.clone();
                                                compound_ast_node.line = line;

                                                //println!("{:?}", compound_ast_node);

                                                self.ast_stack.push(compound_ast_node.id);

                                                node_map.insert(block_ast_node.id, block_ast_node);
                                                node_map.insert(compound_ast_node.id, compound_ast_node);
                                            }
                                        }

                                        // compound_statement -> OPENING_CURLY_BRACKET CLOSING_CURLY_BRACKET
                                        188 => {
                                            //debug_node_stack.pop();

                                            // push a dummy compound statement otherwise the stack is empty and the other rule code crashes
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("compound_statement {{}}"));

                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", debug_node_id, debug_node_id, String::from("compound_statement {{}}")).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // create a block since a compound AST node needs to have a block
                                                let mut block_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                block_ast_node.node_type = AstNodeType::Block;
                                                block_ast_node.file = file.clone();
                                                block_ast_node.line = line;

                                                // no block items

                                                // create compound AST node
                                                let mut compound_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                compound_ast_node.node_type = AstNodeType::Compound;
                                                compound_ast_node.lhs = Some(block_ast_node.id);
                                                compound_ast_node.file = file.clone();
                                                compound_ast_node.line = line;

                                                self.ast_stack.push(compound_ast_node.id);

                                                node_map.insert(compound_ast_node.id, compound_ast_node);
                                                node_map.insert(block_ast_node.id, block_ast_node);
                                            }
                                        }

                                        // declaration_or_statement_list -> declaration declaration_or_statement_list
                                        189 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration_or_statement_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration_or_statement_list")).as_str());

                                            // declaration - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // declaration_or_statement_list - take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - declaration_or_statement_list -> declaration declaration_or_statement_list
                                            //

                                            if self.construct_ast {

                                                // the child counter is used by rule 184 which will take that many
                                                // children from the ast stack and insert them into the compound element
                                                //self.child_counter = self.child_counter + 1;
                                                self.increment_child_counter();

                                                // println!("child_counter: {}", self.child_counter);

                                                let wrap_into_block_item = false;
                                                if wrap_into_block_item {

                                                    let second_ast_node = self.ast_stack_pop().unwrap(); // declaration_or_statement_list
                                                    let first_ast_node = self.ast_stack_pop().unwrap(); // declaration

                                                    // wrap declaration into BlockItem
                                                    let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                    block_item_ast_node.lhs = Some(first_ast_node);
                                                    block_item_ast_node.file = file.clone();
                                                    block_item_ast_node.line = line;

                                                    self.ast_stack.push(block_item_ast_node.id);
                                                    self.ast_stack.push(second_ast_node);

                                                    node_map.insert(block_item_ast_node.id, block_item_ast_node);
                                                }
                                            }
                                        }

                                        // declaration_or_statement_list -> declaration
                                        190 => {
                                            self.node_to_node("declaration_or_statement_list", found_rule.original_id, string_buffer, debug_node_stack);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // the child counter is used by the 184, 185, 186
                                                // rules which constructs compound statements
                                                //self.child_counter = self.child_counter + 1;
                                                self.increment_child_counter();

                                                // // DEBUG
                                                // println!("child_counter: {}", self.child_counter);
                                                // loop {
                                                //     let temp_node = self.ast_stack_pop().unwrap();
                                                //     println!("{:?}", temp_node);
                                                //     if temp_node.node_type == AstNodeType::EmptyStatement {
                                                //         break;
                                                //     }
                                                // }
                                            }
                                        }

                                        // declaration_or_statement_list -> statement declaration_or_statement_list
                                        191 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);

                                            //println!("[parser::consume] {} Rule 191", debug_node_id);

                                            let debug_node = DebugNode::new(debug_node_id, String::from("declaration_or_statement_list"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("declaration_or_statement_list")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("{:?}", debug_node_id);

                                            //
                                            // AST - declaration_or_statement_list -> statement declaration_or_statement_list
                                            //

                                            if self.construct_ast {

                                                // affects: case-statements, default-statement,

                                                // the child counter is used by the 184, 185, 186
                                                // rules which constructs compound statements
                                                self.increment_child_counter();

                                                // // DEBUG
                                                // println!("child_counter: {}", self.child_counter);
                                                // loop {
                                                //     let temp_node = self.ast_stack_pop().unwrap();
                                                //     println!("{:?}", temp_node);
                                                //     if temp_node.node_type == AstNodeType::EmptyStatement {
                                                //         break;
                                                //     }
                                                // }
                                            }
                                        }

                                        // declaration_or_statement_list -> statement
                                        192 => {

                                            let node_id = self.node_to_node("declaration_or_statement_list", found_rule.original_id, string_buffer, debug_node_stack);

                                            //println!("[parser::consume] {} Rule 192", node_id);

                                            //
                                            // AST
                                            //

                                            if self.construct_ast {

                                                // the child counter is used by the 184, 185, 186
                                                // rules which constructs compound statements
                                                self.increment_child_counter();

                                                // // DEBUG
                                                // println!("child_counter: {}", self.child_counter);
                                                // loop {
                                                //     let temp_node = self.ast_stack_pop().unwrap();
                                                //     println!("{:?}", temp_node);
                                                //     if temp_node.node_type == AstNodeType::EmptyStatement {
                                                //         break;
                                                //     }
                                                // }
                                            }
                                        }

                                        // expression_statement -> expression SEMICOLON
                                        193 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("expression_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("expression_statement")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // ;
                                            // create new node id
                                            // create new node with node id and label
                                            let semicolon_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let semicolon_node = DebugNode::new(semicolon_node_id, String::from(";"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", semicolon_node_id, semicolon_node_id, String::from(";")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, semicolon_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // expression_statement -> SEMICOLON
                                        194 => {
                                            // this affects switch-case and for loops. For loops expect at least a single body statement
                                            let output_empty_statement = true;
                                            if output_empty_statement {
                                                // create new node id
                                                // create new node with node id and label
                                                let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let debug_node = DebugNode::new(debug_node_id, String::from("expression_statement"));
                                                // print new node into string buffer. e.g.    0 [label="test"]
                                                string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("expression_statement")).as_str());

                                                // ;
                                                // create new node id
                                                // create new node with node id and label
                                                let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                                let equals_node = DebugNode::new(equals_node_id, String::from(";"));
                                                string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", equals_node_id, equals_node_id, String::from(";")).as_str());
                                                string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                                // push new node to stack
                                                debug_node_stack.push(debug_node);
                                            }

                                            //
                                            // AST - expression_statement -> SEMICOLON
                                            //

                                            if self.construct_ast {

                                                if output_empty_statement {
                                                    let mut empty_statement_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    empty_statement_ast_node.node_type = AstNodeType::EmptyStatement;
                                                    empty_statement_ast_node.file = file.clone();
                                                    empty_statement_ast_node.line = line;

                                                    self.ast_stack.push(empty_statement_ast_node.id);

                                                    node_map.insert(empty_statement_ast_node.id, empty_statement_ast_node);
                                                }
                                            }
                                        }

                                        // selection_statement -> IF OPENING_BRACKET expression CLOSING_BRACKET statement
                                        195 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("selection_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("selection_statement")).as_str());

                                            // if
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("if"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("if")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - selection_statement -> IF OPENING_BRACKET expression CLOSING_BRACKET statement
                                            //

                                            if self.construct_ast {

                                                let first_ast_node = self.ast_stack_pop().unwrap(); // compound > block > block_items/statements
                                                let second_ast_node_id = self.ast_stack_pop().unwrap(); // binary expression for if
                                                let second_ast_node = node_map.get(&second_ast_node_id).unwrap();

                                                // println!("{:?}", first_ast_node);
                                                // println!("{:?}", second_ast_node);

                                                if second_ast_node.node_type == AstNodeType::Binary {

                                                    // e.g. if (1 < 2)

                                                    let mut expression_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expression_ast_node.node_type = AstNodeType::Expression;
                                                    expression_ast_node.lhs = Some(second_ast_node.id);
                                                    expression_ast_node.file = file.clone();
                                                    expression_ast_node.line = line;

                                                    let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    ast_node.node_type = AstNodeType::If;
                                                    ast_node.lhs = Some(first_ast_node);
                                                    ast_node.expression = Some(expression_ast_node.id);
                                                    ast_node.file = file.clone();
                                                    ast_node.line = line;

                                                    self.ast_stack.push(ast_node.id);

                                                    node_map.insert(expression_ast_node.id, expression_ast_node);
                                                    node_map.insert(ast_node.id, ast_node);

                                                } else if second_ast_node.node_type == AstNodeType::Identifier {

                                                    // e.g. if (var_test)

                                                    let mut expression_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expression_ast_node.node_type = AstNodeType::Expression;
                                                    expression_ast_node.lhs = Some(second_ast_node.id);
                                                    expression_ast_node.file = file.clone();
                                                    expression_ast_node.line = line;

                                                    let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    ast_node.node_type = AstNodeType::If;
                                                    ast_node.lhs = Some(first_ast_node);
                                                    ast_node.expression = Some(expression_ast_node.id);
                                                    ast_node.file = file.clone();
                                                    ast_node.line = line;

                                                    self.ast_stack.push(ast_node.id);

                                                    node_map.insert(expression_ast_node.id, expression_ast_node);
                                                    node_map.insert(ast_node.id, ast_node);

                                                } else {

                                                    println!("second_ast_node: {:?}", second_ast_node);
                                                    println!("second_ast_node.node_type: {:?}", second_ast_node.node_type);

                                                    println!("I forgot, what this case was meant for!
                                                        I do not know of an example that triggers this part!");

                                                    /*
                                                    let third_ast_node = self.ast_stack_pop().unwrap();

                                                    let mut expression_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expression_ast_node.node_type = AstNodeType::Expression;
                                                    expression_ast_node.lhs = Some(Box::new(third_ast_node));

                                                    let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    ast_node.node_type = AstNodeType::If;
                                                    ast_node.lhs = Some(expression_ast_node.id);
                                                    ast_node.rhs = Some(Box::new(second_ast_node));
                                                    ast_node.expression = Some(Box::new(first_ast_node));

                                                    self.ast_stack.push(ast_node.id);
                                                    */
                                                }
                                            }
                                        }

                                        // selection_statement -> IF OPENING_BRACKET expression CLOSING_BRACKET statement ELSE statement
                                        196 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("selection_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", debug_node_id, String::from("selection_statement")).as_str());

                                            // if
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("if"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("if")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // if-branch

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // else-branch

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();

                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());
                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - selection_statement -> IF OPENING_BRACKET expression CLOSING_BRACKET statement ELSE statement
                                            //

                                            if self.construct_ast {

                                                let first_ast_node = self.ast_stack_pop().unwrap();
                                                let second_ast_node_id = self.ast_stack_pop().unwrap();
                                                let second_ast_node = node_map.get(&second_ast_node_id).unwrap();

                                                if second_ast_node.node_type == AstNodeType::Binary {

                                                    // build AST node for expression
                                                    let mut expression_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expression_ast_node.node_type = AstNodeType::Expression;
                                                    expression_ast_node.lhs = Some(second_ast_node.id);
                                                    expression_ast_node.file = file.clone();
                                                    expression_ast_node.line = line;

                                                    // build AST node for IF
                                                    let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    ast_node.node_type = AstNodeType::If;
                                                    ast_node.lhs = Some(first_ast_node);
                                                    ast_node.expression = Some(expression_ast_node.id);
                                                    ast_node.file = file.clone();
                                                    ast_node.line = line;

                                                    self.ast_stack.push(ast_node.id);

                                                    node_map.insert(expression_ast_node.id, expression_ast_node);
                                                    node_map.insert(ast_node.id, ast_node);

                                                } else {

                                                    let third_ast_node = self.ast_stack_pop().unwrap();

                                                    // build AST node for expression
                                                    let mut expression_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    expression_ast_node.node_type = AstNodeType::Expression;
                                                    expression_ast_node.lhs = Some(third_ast_node);
                                                    expression_ast_node.file = file.clone();
                                                    expression_ast_node.line = line;

                                                    // build AST node for IF
                                                    let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                    ast_node.node_type = AstNodeType::If;
                                                    ast_node.lhs = Some(second_ast_node.id);
                                                    ast_node.rhs = Some(first_ast_node);
                                                    ast_node.expression = Some(expression_ast_node.id);
                                                    ast_node.file = file.clone();
                                                    ast_node.line = line;

                                                    self.ast_stack.push(ast_node.id);

                                                    node_map.insert(expression_ast_node.id, expression_ast_node);
                                                    node_map.insert(ast_node.id, ast_node);
                                                }
                                            }
                                        }

                                        // selection_statement -> SWITCH OPENING_BRACKET expression CLOSING_BRACKET statement
                                        197 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("selection_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("selection_statement")).as_str());

                                            // SWITCH
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("switch"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("switch")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // (
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from("(")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // )
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(")"));
                                            string_buffer.push_str(format!("{:?} [label=\"{} {}\"]\n", lessthan_node_id, lessthan_node_id, String::from(")")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - selection_statement -> SWITCH OPENING_BRACKET expression CLOSING_BRACKET statement
                                            //

                                            if self.construct_ast {

                                                // println!("{:?}", debug_node_id);

                                                if self.child_counter > 0 {
                                                    panic!("SWITCH child_counter {}", self.child_counter);
                                                }

                                                // loop {
                                                //     let temp_node = self.ast_stack_pop().unwrap();
                                                //     println!("{:?}", temp_node);
                                                //     if temp_node.node_type == AstNodeType::EmptyStatement {
                                                //         break;
                                                //     }
                                                // }

                                                let statement_ast_node_id = self.ast_stack_pop().unwrap();
                                                let statement_ast_node = node_map.get(&statement_ast_node_id).unwrap();
                                                // println!("{:?}", statement_ast_node);

                                                // let inner_ast_node_id = statement_ast_node.lhs.unwrap();
                                                // let inner_ast_node = node_map.get(&inner_ast_node_id).unwrap();

                                                // let compound_ast_node_id = inner_ast_node.lhs.unwrap();
                                                // let compound_ast_node = node_map.get(&compound_ast_node_id).unwrap();

                                                let compound_ast_node_id = statement_ast_node.lhs.unwrap();
                                                let compound_ast_node = node_map.get(&compound_ast_node_id).unwrap().clone();

                                                // println!("compound_ast_node: {:?}", compound_ast_node);

                                                // let compound_ast_node_id = statement_ast_node.lhs.unwrap();
                                                // let mut block_ast_node = compound_ast_node.lhs.unwrap();

                                                let switch_expression_ast_node = self.ast_stack_pop().unwrap();

                                                // switch
                                                let mut switch_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                switch_ast_node.node_type = AstNodeType::Switch;
                                                switch_ast_node.expression = Some(switch_expression_ast_node);
                                                switch_ast_node.file = file.clone();
                                                switch_ast_node.line = line;

                                                // let mut temp_items = Vec::<AstNode>::new();

                                                let mut case_default: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                //node_map.insert(case_default.id, case_default);
                                                case_default.file = file.clone();
                                                case_default.line = line;

                                                let is_first: bool = true;

                                                let all_statements_ast_node_id = compound_ast_node.lhs.unwrap();
                                                let all_statements_ast_node = node_map.get(&all_statements_ast_node_id).unwrap().clone();

                                                // DEBUG
                                                if debug {
                                                    println!("all_statements_ast_node: {:?}", all_statements_ast_node);
                                                }

                                                let len = all_statements_ast_node.block_items.len();

                                                // DEBUG
                                                if debug {
                                                    println!("len = {}", len);
                                                }

                                                for i in 0..len {

                                                    let temp_node_id = all_statements_ast_node.block_items[i];
                                                    let temp_node = node_map.get(&temp_node_id).unwrap();
                                                    match temp_node.node_type {

                                                        AstNodeType::Case => {
                                                            // DEBUG
                                                            if debug {
                                                                println!("{:?}", temp_node);
                                                            }

                                                            let first_case_block_item_id = temp_node.block_items[0];

                                                            case_default.block_items.push(first_case_block_item_id);
                                                            case_default.node_type = AstNodeType::Case;
                                                            case_default.expression = temp_node.expression;

                                                            switch_ast_node.block_items.push(case_default.id);

                                                            node_map.insert(case_default.id, case_default);


                                                            // new node
                                                            case_default = AstNode::new(self.get_new_ast_node_id());
                                                            case_default.file = file.clone();
                                                            case_default.line = line;
                                                        }

                                                        AstNodeType::Default => {
                                                            // println!("{:?}", temp_node);

                                                            let first_default_block_item_id = temp_node.block_items[0];

                                                            case_default.block_items.push(first_default_block_item_id);
                                                            case_default.node_type = AstNodeType::Default;

                                                            switch_ast_node.block_items.push(case_default.id);

                                                            node_map.insert(case_default.id, case_default);

                                                            // new node
                                                            case_default = AstNode::new(self.get_new_ast_node_id());
                                                            case_default.file = file.clone();
                                                            case_default.line = line;
                                                        }

                                                        // AstNodeType::Case | AstNodeType::Default => {

                                                        //     // // if there is an old case or default from an older iteration
                                                        //     // if !is_first {

                                                        //     //     // put the old case or default into the switch
                                                        //     //     //switch_ast_node.block_items.push(Box::new(case_default));
                                                        //     //     temp_items.push(case_default);
                                                        //     // }

                                                        //     // is_first = false;

                                                        //     // // temp_node.block_items.push(temp_node.lhs.expect("REASON"));
                                                        //     // //let lhs_item = temp_node.lhs.unwrap();

                                                        //     // case_default = temp_node.clone();
                                                        // }

                                                        _ => {
                                                            // temp_items.push(*temp_node);

                                                            // println!("{:?}", case_default.lhs);
                                                            case_default.block_items.push(temp_node_id);
                                                        }
                                                    }

                                                    if all_statements_ast_node.block_items.len() == 0 {
                                                        break;
                                                    }
                                                }

                                                // for i in 0..temp_items.len() {
                                                //     let temp_node = temp_items.pop().unwrap();
                                                //     switch_ast_node.block_items.push(temp_node.id);
                                                // }

                                                // switch_ast_node.block_items.push(case_default.id);
                                                // node_map.insert(case_default.id, case_default);

                                                self.ast_stack.push(switch_ast_node.id);

                                                node_map.insert(switch_ast_node.id, switch_ast_node);
                                                // node_map.insert(case_default.id, case_default);
                                            }
                                        }

                                        // iteration_statement -> WHILE OPENING_BRACKET expression CLOSING_BRACKET statement
                                        198 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("iteration_statement (WHILE)"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("iteration_statement WHILE")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - iteration_statement -> WHILE OPENING_BRACKET expression CLOSING_BRACKET statement
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node = self.ast_stack_pop().unwrap();
                                                let statement_ast_node = self.ast_stack_pop().unwrap();

                                                // while
                                                let mut while_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                while_ast_node.node_type = AstNodeType::While;
                                                while_ast_node.lhs = Some(statement_ast_node);
                                                while_ast_node.rhs = Some(expression_ast_node);
                                                while_ast_node.string_val = "WHILE: insert label here!".to_string();
                                                while_ast_node.file = file.clone();
                                                while_ast_node.line = line;

                                                // statement
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Statement;
                                                ast_node.lhs = Some(while_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(while_ast_node.id, while_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // iteration_statement -> DO statement WHILE OPENING_BRACKET expression CLOSING_BRACKET SEMICOLON
                                        199 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("selection_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("selection_statement")).as_str());

                                            // DO
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("do"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("do")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // WHILE
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("WHILE"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("WHILE")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // (
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from("("));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from("(")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // )
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(")"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from(")")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // ;
                                            // create new node id
                                            // create new node with node id and label
                                            let lessthan_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let lessthan_node = DebugNode::new(lessthan_node_id, String::from(";"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", lessthan_node_id, String::from(";")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, lessthan_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - iteration_statement -> DO statement WHILE OPENING_BRACKET expression CLOSING_BRACKET SEMICOLON
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node_id = self.ast_stack_pop().unwrap();
                                                // println!("expression_ast_node_id: {:?}", expression_ast_node_id);

                                                let body_ast_node_id = self.ast_stack_pop().unwrap();
                                                // println!("body_ast_node_id: {:?}", body_ast_node_id);

                                                // DoWhile
                                                let mut for_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                for_ast_node.node_type = AstNodeType::DoWhile;
                                                for_ast_node.expression = Some(expression_ast_node_id); // condition, e.g. a < 10
                                                for_ast_node.block_items.push(body_ast_node_id);
                                                for_ast_node.string_val = "DO_WHILE: insert label here!".to_string();
                                                for_ast_node.file = file.clone();
                                                for_ast_node.line = line;

                                                // statement
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Statement;
                                                ast_node.lhs = Some(for_ast_node.id);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(for_ast_node.id, for_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 200;iteration_statement;FOR;OPENING_BRACKET;expression_statement;expression_statement;CLOSING_BRACKET;statement
                                        200 => {
                                            todo!();
                                        }

                                        // iteration_statement -> FOR OPENING_BRACKET expression_statement expression_statement expression CLOSING_BRACKET statement
                                        201 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("iteration_statement (FOR)"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("iteration_statement FOR")).as_str());

                                            // take old node from stack - expression_statement - (initializer)
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - expression_statement - (continuation predicate)
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - expression - (post loop update)
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack - statement (body)
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - iteration_statement -> FOR OPENING_BRACKET
                                            //          expression_statement expression_statement expression CLOSING_BRACKET statement
                                            //

                                            if self.construct_ast {

                                                let body_ast_node = self.ast_stack_pop().unwrap(); // (body)
                                                // println!("body: {:?}", body_ast_node);

                                                let post_ast_node = self.ast_stack_pop().unwrap(); // (post loop update)

                                                let expression_ast_node = self.ast_stack_pop().unwrap(); // (continuation predicate)

                                                let init_ast_node = self.ast_stack_pop().unwrap(); // (initializer)
                                                // println!("init: {:?}", init_ast_node);

                                                // for
                                                let mut for_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                for_ast_node.node_type = AstNodeType::For;
                                                for_ast_node.lhs = Some(init_ast_node); // initialization, e.g.: a = 0
                                                for_ast_node.expression = Some(expression_ast_node); // condition, e.g. a < 10
                                                for_ast_node.rhs = Some(post_ast_node); // post: e.g.: a = a + 1
                                                for_ast_node.string_val = "FOR: insert label here!".to_string();
                                                for_ast_node.file = file.clone();
                                                for_ast_node.line = line;

                                                for_ast_node.block_items.push(body_ast_node);

                                                // statement
                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Statement;
                                                ast_node.lhs = Some(for_ast_node.id);

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(for_ast_node.id, for_ast_node);
                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // 202;jump_statement;GOTO;IDENTIFIER
                                        202 => {
                                            todo!();
                                        }

                                        // 203;jump_statement;CONTINUE
                                        203 => {
                                            todo!();
                                        }

                                        // jump_statement -> BREAK
                                        204 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("jump_statement"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{:?} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("jump_statement")).as_str());

                                            // break
                                            // create new node id
                                            // create new node with node id and label
                                            let equals_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let equals_node = DebugNode::new(equals_node_id, String::from("break"));
                                            string_buffer.push_str(format!("{:?} [label=\"{}\"]\n", equals_node_id, String::from("break")).as_str());
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, equals_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - jump_statement -> BREAK
                                            //

                                            if self.construct_ast {

                                                let mut break_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                break_ast_node.node_type = AstNodeType::Break;
                                                break_ast_node.file = file.clone();
                                                break_ast_node.line = line;

                                                self.ast_stack.push(break_ast_node.id);

                                                node_map.insert(break_ast_node.id, break_ast_node);
                                            }
                                        }

                                        // jump_statement -> RETURN expression SEMICOLON
                                        205 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("jump_statement RETURN"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("jump_statement RETURN")).as_str());

                                            // take old node from stack - expression
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - jump_statement -> RETURN expression SEMICOLON
                                            //

                                            if self.construct_ast {

                                                let expression_ast_node = self.ast_stack_pop().unwrap();

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Return;
                                                ast_node.lhs = Some(expression_ast_node);
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // jump_statement -> RETURN SEMICOLON
                                        206 => {

                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("jump_statement RETURN"));

                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("jump_statement RETURN")).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            //
                                            // AST - jump_statement -> RETURN SEMICOLON
                                            //

                                            if self.construct_ast {

                                                let mut ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                ast_node.node_type = AstNodeType::Return;
                                                ast_node.file = file.clone();
                                                ast_node.line = line;

                                                self.ast_stack.push(ast_node.id);

                                                node_map.insert(ast_node.id, ast_node);
                                            }
                                        }

                                        // translation_unit -> translation_unit external_declaration
                                        207 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("translation_unit"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("translation_unit")).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // take old node from stack
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);
                                        }

                                        // translation_unit -> external_declaration
                                        208 => {
                                            self.node_to_node("translation_unit", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // external_declaration -> function_definition
                                        209 => {
                                            self.node_to_node("external_declaration", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // external_declaration -> declaration
                                        210 => {
                                            self.node_to_node("external_declaration", found_rule.original_id, string_buffer, debug_node_stack);
                                        }

                                        // function_definition -> declaration_specifiers declarator compound_statement
                                        211 => {
                                            // create new node id
                                            // create new node with node id and label
                                            let debug_node_id = DEBUG_NODE_COUNTER.fetch_add(1, Ordering::SeqCst);
                                            let debug_node = DebugNode::new(debug_node_id, String::from("function_definition"));
                                            // print new node into string buffer. e.g.    0 [label="test"]
                                            string_buffer.push_str(format!("{} [label=\"{} Rule:{} {}\"]\n", debug_node_id, debug_node_id, found_rule.original_id, String::from("function_definition")).as_str());

                                            // declaration_specifiers
                                            let old_debug_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, old_debug_node.id).as_str());

                                            // declarator
                                            let declarator_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, declarator_node.id).as_str());

                                            // compound_statement
                                            let compound_statement_node = debug_node_stack.pop().unwrap();
                                            // print transition from old node id to new node id into string buffer. e.g. 0 -> 1 [label="Symbol(h)"];
                                            string_buffer.push_str(format!("  {:?} -> {:?}\n", debug_node_id, compound_statement_node.id).as_str());

                                            // push new node to stack
                                            debug_node_stack.push(debug_node);

                                            // println!("debug_node_id: {}", debug_node_id);

                                            //
                                            // AST - function_definition -> declaration_specifiers declarator compound_statement
                                            //

                                            if self.construct_ast {

                                                // DEBUG
                                                if debug {
                                                    self.print_ast_stack(node_map);
                                                }

                                                let mut function_definition_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_definition_ast_node.node_type = AstNodeType::FunctionDeclaration;
                                                function_definition_ast_node.file = file.clone();
                                                function_definition_ast_node.line = line;

                                                // function name
                                                //
                                                let mut function_name: String = String::new();

                                                // this loop iterates until a AstNodeType::TypeSpecifier or
                                                // AstNodeType::DataType node is found
                                                let mut done = false;
                                                while !done {

                                                    // DEBUG
                                                    if debug {
                                                        self.print_ast_stack(node_map);
                                                    }

                                                    // move all nodes that are currently on the AST stack
                                                    // into the function body until a AstNodeType::TypeSpecifier
                                                    // is encountered, which is interpreted as the return value
                                                    // of the declared function
                                                    let sub_ast_node_id = self.ast_stack_pop().unwrap();
                                                    let sub_ast_node = node_map.get(&sub_ast_node_id).unwrap();

                                                    match sub_ast_node.node_type.clone() {

                                                        AstNodeType::BlockItem => {
                                                            function_definition_ast_node.block_items.push(sub_ast_node.id);
                                                        }

                                                        AstNodeType::Compound => {
                                                            // LHS contains the block, the block contains all statements as block_items
                                                            function_definition_ast_node.lhs = sub_ast_node.lhs;
                                                        }

                                                        AstNodeType::Declaration => {
                                                            // nop
                                                        }

                                                        AstNodeType::StructureDeclaration => {
                                                            //
                                                            // Return Value
                                                            //

                                                            let type_name = sub_ast_node.string_val.clone();

                                                            // DEBUG
                                                            // println!("[Parser] type_name: '{}'", type_name);

                                                            let ts = self.type_system.borrow_mut();
                                                            let data_type = ts.get(&type_name).unwrap();

                                                            function_definition_ast_node.set_analyzed_data_type(data_type.clone());

                                                            // Assumption: return-value data-type of function
                                                            // return-value data-type of function
                                                            function_definition_ast_node.rhs = Some(sub_ast_node.id);

                                                            // abort the loop here, since the function declaration is complete
                                                            done = true;
                                                        }

                                                        AstNodeType::TypeSpecifier(type_name) => {
                                                            //
                                                            // Return Value
                                                            //

                                                            // DEBUG
                                                            // println!("type_name: '{}'", type_name);

                                                            let ts = self.type_system.borrow_mut();
                                                            let data_type = ts.get(&type_name).unwrap();

                                                            function_definition_ast_node.set_analyzed_data_type(data_type.clone());

                                                            // Assumption: return-value data-type of function
                                                            // return-value data-type of function
                                                            function_definition_ast_node.rhs = Some(sub_ast_node.id);

                                                            // abort the loop here, since the function declaration is complete
                                                            done = true;
                                                        }

                                                        AstNodeType::DataType => {
                                                            //
                                                            // Return Value
                                                            //

                                                            let analyzed_data_type = sub_ast_node.get_analyzed_data_type();

                                                            // DEBUG
                                                            // println!("analyzed_data_type: {}", analyzed_data_type);

                                                            // ASSERT: need a type
                                                            assert_ne!(analyzed_data_type, DataType::DataTypeUnknown);
                                                            function_definition_ast_node.set_analyzed_data_type(analyzed_data_type);

                                                            // Assumption: return-value data-type of function
                                                            // return-value data-type of function
                                                            function_definition_ast_node.rhs = Some(sub_ast_node.id);

                                                            // abort the loop here, since the function declaration is complete
                                                            done = true;
                                                        }

                                                        AstNodeType::Pointer => {

                                                            //
                                                            // Return Value
                                                            //

                                                            let mut analyzed_data_type: DataType = DataType::DataTypeUnknown;

                                                            if let Some(rhs_ast_node_id) = sub_ast_node.rhs {
                                                                // println!("[Parser] rhs_ast_node_id: {:?}", rhs_ast_node_id);
                                                                let rhs_ast_node = node_map.get(&rhs_ast_node_id).unwrap();
                                                                // println!("[Parser] rhs_ast_node: {:?}", rhs_ast_node);
                                                                let inner: DataType = DataType::from_str(rhs_ast_node.string_val.as_str()).expect("Need Type");
                                                                analyzed_data_type = DataType::DataTypePointer(Box::new(inner));

                                                                // return-value data-type of function
                                                                function_definition_ast_node.rhs = Some(sub_ast_node.id);
                                                            }

                                                            assert_ne!(analyzed_data_type, DataType::DataTypeUnknown);

                                                            function_definition_ast_node.set_analyzed_data_type(analyzed_data_type);

                                                            // abort the loop here, since the function declaration is complete
                                                            done = true;
                                                        }

                                                        AstNodeType::Statement => {
                                                            // wrap statement into BlockItem
                                                            let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                            block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                            block_item_ast_node.lhs = Some(sub_ast_node.id);
                                                            block_item_ast_node.file = file.clone();
                                                            block_item_ast_node.line = line;

                                                            function_definition_ast_node.block_items.push(block_item_ast_node.id);

                                                            node_map.insert(block_item_ast_node.id, block_item_ast_node);
                                                        }

                                                        AstNodeType::FunctionDeclaration => {
                                                            if let Some(function_name_ast_node_id) = sub_ast_node.function_name_ast_node {
                                                                let function_name_ast_node = node_map.get(&function_name_ast_node_id).unwrap();
                                                                function_name = function_name_ast_node.string_val.clone();
                                                            }
                                                            function_definition_ast_node.parameters = sub_ast_node.parameters.clone();

                                                            // ASSERT - there should be a non-empty name for the function to call
                                                            assert!(function_name.len() > 0);

                                                            // TODO: no mnemonic names are allowed
                                                            assert_ne!(function_name, "add", "Function Name invalid! Function Name is: '{}'. Cannot name function like an assembler mnemonic!", function_name);
                                                            assert_ne!(function_name, "mul", "Function Name invalid! Function Name is: '{}'. Cannot name function like an assembler mnemonic!", function_name);
                                                        }

                                                        AstNodeType::InlineAssembly => {
                                                            // wrap statement into BlockItem
                                                            let mut block_item_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                            block_item_ast_node.node_type = AstNodeType::BlockItem;
                                                            block_item_ast_node.lhs = Some(sub_ast_node.id);
                                                            block_item_ast_node.file = file.clone();
                                                            block_item_ast_node.line = line;

                                                            function_definition_ast_node.block_items.push(block_item_ast_node.id);

                                                            node_map.insert(block_item_ast_node.id, block_item_ast_node);
                                                        }

                                                        _ => {
                                                            function_definition_ast_node.block_items.push(sub_ast_node.id);
                                                        }
                                                    }
                                                }

                                                // // LHS contains the block, the block contains all statements as block_items
                                                // function_definition_ast_node.lhs = Some(Box::new(function_body_block_ast_node));

                                                //
                                                // function name
                                                //

                                                // there should be a non-empty name for the function to call
                                                assert!(function_name.len() > 0);

                                                let mut function_name_ast_node: AstNode = AstNode::new(self.get_new_ast_node_id());
                                                function_name_ast_node.string_val = function_name.clone();
                                                function_name_ast_node.node_type = AstNodeType::Identifier;
                                                function_name_ast_node.file = file.clone();
                                                function_name_ast_node.line = line;

                                                function_definition_ast_node.function_name_ast_node = Some(function_name_ast_node.id);

                                                self.ast_stack.push(function_definition_ast_node.id);

                                                node_map.insert(function_name_ast_node.id, function_name_ast_node);
                                                node_map.insert(function_definition_ast_node.id, function_definition_ast_node);
                                            }
                                        }

                                        _ => {
                                            panic!("{}", format!("Unhandled rule {:?}!\n", found_rule.original_id).as_str());
                                        }
                                    }
                                }

/*
                                // If parser has buffered any inline assembly nodes, insert
                                // them now
                                //
                                //

                                if self.inline_assembly_list.len() > 0 {

                                    //let mut function_found: bool = false;
                                    //for i in 0..self.ast_stack.len() {
                                    //    let ast_node_id = self.ast_stack.get(i).unwrap();
                                    //    let ast_node = node_map.get(&ast_node_id).unwrap();
                                    //    if ast_node.node_type == AstNodeType::FunctionDeclaration {
                                    //        function_found = true;
                                    //        break;
                                    //    }
                                    //}

                                    let top_ast_node_id = self.ast_stack_peek();
                                    let top_ast_node = node_map.get(&top_ast_node_id).unwrap();

                                    let mut function_found = false;
                                    if top_ast_node.node_type == AstNodeType::FunctionDeclaration {

                                        let inline_assembly_id = self.inline_assembly_list.get(0).unwrap();

                                        // because of Rule 187
                                        // compound_statement -> OPENING_CURLY_BRACKET declaration_or_statement_list CLOSING_CURLY_BRACKET
                                        // the variable self.child_counter needs to be incremented or otherwise the
                                        // inline_assembly node will not be copied into the function declaration body

                                        self.ast_stack.push(inline_assembly_id.clone());

                                        function_found = true;
                                    }

                                    if function_found {
                                        self.increment_child_counter();
                                    }

                                    //self.inline_assembly_list.clear();

                                    // todo!();
                                }
 */
                                // Update the parse stack
                                //
                                //

                                // push the LHS that the rule has been reduced to
                                let t6 = ParseStackElementType::<String>::RuleElement(found_rule.lhs.clone());
                                let e6 = ParseStackElement {
                                    element_type: t6,
                                    data: String::from(""),
                                    file: file.clone(),
                                    line: line
                                };
                                self.stack.push(e6);

                                // push the LHS that the rule has been reduced to
                                //self.stack.push(ParseStackElement::<String>::RuleElement(found_rule.lhs));
                            }

                            if debug {
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                println!("[Parser::consume] Step: {}", step);
                                println!("[Parser::consume] Stack After: {:?}", self.stack);
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                            }

                            false
                        }

                        ParseTableCell::Accept => {
                            // DEBUG
                            if debug {
                                println!("[Parser::consume] ACCEPT !!!!");
                            }

                            // DEBUG
                            if debug {
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                                println!("[Parser::consume] Step: {}", step);
                                println!("[Parser::consume] Stack After: {:?}", self.stack);
                                println!(".:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.:.");
                            }

                            true
                        }

                        _ => {
                            panic!("[Parser::consume] NIY!");
                        }

                    }
                }
            }
        }
    }

    fn process_typedef(&mut self, node_map: &mut Box<HashMap<usize, AstNode>>,) {

        let debug = false;

        // DEBUG
        //self.print_ast_stack(node_map);

        // // reset
        // self.set_typedef_active(false);
        // self.typedef_found = false;
        // self.last_type_specifier = String::new();
        // self.last_source_type = String::new();

        // take the new-type identifier from the ast stack
        let new_type_ast_node_id = self.ast_stack_pop().unwrap();
        let new_type_ast_node = node_map.get(&new_type_ast_node_id).unwrap().clone();

        // DEBUG
        //println!("[Parser][Rule-136] new-type: '{}'", &new_type_ast_node.string_val);

        // take the type node from the ast stack
        let old_type_ast_node_id = self.ast_stack_pop().unwrap();
        let old_type_ast_node = node_map.get(&old_type_ast_node_id).unwrap().clone();
        // DEBUG
        //println!("[Parser][Rule-136] old_type: '{}'", &old_type_ast_node.string_val);

        // take the qualifier (signed / unsigned) or struct node from the ast stack
        let temp_ast_node_id = self.ast_stack_pop().unwrap();
        let temp_ast_node = node_map.get(&temp_ast_node_id).unwrap().clone();
        // DEBUG
        //println!("[Parser][Rule-136] qualifier: '{}'", &temp_ast_node.string_val);

        // Put the nodes back because another rule will build the AST from it
        self.ast_stack.push(temp_ast_node_id);
        self.ast_stack.push(old_type_ast_node_id);
        self.ast_stack.push(new_type_ast_node_id);

        // DEBUG
        //self.print_ast_stack(node_map);

        let mut old_type = String::new();
        if temp_ast_node.string_val == "TYPEDEF" {
            old_type = old_type_ast_node.string_val.clone();
        } else if temp_ast_node.string_val == "STRUCT" {
            // println!("old_type_ast_node: {:?}", old_type_ast_node);
            old_type = old_type_ast_node.string_val.clone();

            // DEBUG
            // self.print_ast_stack(node_map);

            // the node which describes the struct
            let temp_ast_node_id = self.ast_stack_pop().unwrap();
            let temp_ast_node = node_map.get(&temp_ast_node_id).unwrap().clone();
        } else {
            old_type.push_str(temp_ast_node.string_val.clone().as_str());
            old_type.push_str(" ");
            old_type.push_str(old_type_ast_node.string_val.clone().as_str());

            // // why do we need to do this? it breaks the parser!
            // // take the TYPEDEF node from the AST stack
            // let typedef_ast_node_id = self.ast_stack_pop().unwrap();
            // let typedef_ast_node = node_map.get(&typedef_ast_node_id).unwrap().clone();
            // // println!("[Parser] '{}'", &typedef_ast_node.string_val);
        }

        // println!("[Parser][Rule-136] old_type: '{}'", &old_type);

        //
        // TYPE-SYSTEM
        //

        let mut old_type_name = old_type.clone();
        old_type_name = String::from(old_type_name.trim());
        // println!("old_type_name: '{}'", old_type_name);
        let new_type_name = new_type_ast_node.string_val.clone();

        // DEBUG
        if !debug {
            if LOWER_CASE_TYPES {
                println!("[Parser][Rule-136] [TYPE-SYSTEM-4] Typedeffing: '{}' -> '{}'",
                    old_type_name.to_lowercase(), new_type_name
                );
            } else {
                println!("[Parser][Rule-136] [TYPE-SYSTEM-4] Typedeffing: '{}' -> '{}'",
                    old_type_name, new_type_name
                );
            }
        }

        let mut type_type: DataType = DataType::DataTypeUnknown;
        let mut ts = self.type_system.borrow_mut();
        if let Some(data_type) = ts.get(old_type_name.as_str()) {
            type_type = data_type.clone();
        } else {
            panic!("[Parser][Rule-136] TypeSystem has no type: '{:?}'", old_type_name);
        }

        // This will change how the lexer works. Instead of IDENTIFIERS
        // it will now return a TYPE_NAME token if the input matches a type
        // defined in the type system.
        if LOWER_CASE_TYPES {
            ts.insert(new_type_name.clone().to_lowercase(), type_type.clone());
        } else {
            ts.insert(new_type_name.clone(), type_type.clone());
        }
    }

    fn get_new_ast_node_id(&mut self) -> usize
    {
        let return_value = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);

        //if return_value == 7 {
        //    println!("[get_new_ast_node_id] id: {}", return_value);
        //}

        return_value
    }

    pub fn print_ast_stack(&mut self, node_map: &Box<HashMap<usize, AstNode>>) {
        println!("");
        println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~ AST NODE STACK ~~~~~~~~~~~~~~~~~~~~~~~");
        let ast_stack_len = self.ast_stack.len();
        if ast_stack_len == 0 {
            println!("AST Stack is empty!");
        } else {
            for i in 0..ast_stack_len {
                if i > 0 {
                    println!("");
                }
                let ast_node_id = self.ast_stack[i];
                let ast_node = &node_map.get(&ast_node_id);
                println!("{:?}) {:?}", i+1, &ast_node);
            }
        }
        println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
        println!("");
    }

    // passes a token (parameter: terminal_token_rule_element) to the parser.
    // The parser will now perform one or more steps until it is ready for the next token.
    // it will consume the token which completes a production rule.
    // Then it will potentially perform many reduction operations because one rule reduction
    // may lead to another and so on ...
    pub fn provide_input(&mut self,
        rule_map: &BTreeMap<usize, Rule<String>>,
        step: &mut usize,
        terminal_token_rule_element: &RuleElement<String>, // this is the terminal produced by the lexer
        terminal_value: &String,
        string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        node_map: &mut Box<HashMap::<usize, AstNode>>,
        file: &String,
        line: usize,
    ) -> usize
    {

        // DEBUG for testint the preprocessor, because the API is not flexible enough and
        // always needs a parser, this parser can be disabled
        if self.disabled {
            return 0;
        }

        // let debug = true;
        let debug = false;

        let mut consumed = false;
        while !consumed {

            // DEBUG
            if debug {
                println!("[provide_input] Step: {}, TerminalValue: {}", *step, terminal_value);
            }

            // if the parse rule expects a typename, artificially tell the parser to
            // return a token of type TYPE_NAME instead of IDENTIFIER or whatever else ...
            if self.lexer_produce_type_name {

                // DEBUG
                if debug {
                    println!("test {:?}", terminal_token_rule_element);
                }

                consumed = self.consume(
                    RuleElement::Terminal(String::from("TYPE_NAME")),
                    &terminal_value,
                    &rule_map,
                    string_buffer,
                    debug_node_stack,
                    *step,
                    node_map,
                    file,
                    line);

            } else {

                consumed = self.consume(
                    terminal_token_rule_element.clone(),
                    &terminal_value,
                    &rule_map,
                    string_buffer,
                    debug_node_stack,
                    *step,
                    node_map,
                    file,
                    line);

            }

            *step = *step + 1;
        }

        *step
    }

    fn is_typedef_active(&self) -> bool {
        self.is_typedef_active
    }

    fn set_typedef_active(&mut self, typedef_active: bool) {
        // println!("[PARSER] set_typedef_active({})", typedef_active);
        self.is_typedef_active = typedef_active;
    }
}

pub fn output_parse_table_to_csv(
    parse_table_string_buffer: &mut String,
    parse_table: &HashMap::<usize, HashMap::<RuleElement<String>, ParseTableCell<usize>>>,
    grammar_state_hashmap: &BTreeMap<usize, GrammarState<String>>,
    rules: &mut Vec::<Rule::<String>>,
    rule_ids: &mut Vec::<usize>,
    rule_map: &mut BTreeMap::<usize, Rule<String>>
) {

    let debug: bool = false;

    for i in 0..parse_table.len() {

        let parse_table_row = &parse_table[&i];

        // DEBUG - output parse table row
        // println!("{}) {:?}", i, parse_table_row);

        // write state id
        parse_table_string_buffer.push_str(format!("{}", i).as_str());

        // https://stackoverflow.com/questions/45724517/how-to-iterate-through-a-hashmap-print-the-key-value-and-remove-the-value-in-ru
        for (rule_element, parse_table_cell) in &*parse_table_row {

            // DEBUG
            println!("{:?} / {:?}", rule_element, parse_table_cell);

            parse_table_string_buffer.push_str(";");

            match rule_element {

                RuleElement::Terminal(term) => {
                    // println!("{}", term);

                    // rule element
                    parse_table_string_buffer.push_str(term);
                    parse_table_string_buffer.push_str(".");
                }

                RuleElement::NonTerminal(non_term) => {
                    // println!("{}", non_term);

                    // rule element
                    parse_table_string_buffer.push_str(non_term);
                    parse_table_string_buffer.push_str(".");
                }

                // RuleElement::Epsilon => {
                //     println!("#");

                //     // rule element
                //     parse_table_string_buffer.push_str("#");
                //     parse_table_string_buffer.push_str(".");
                // }

                RuleElement::Closure => {
                    // println!("#");

                    // rule element
                    parse_table_string_buffer.push_str("#");
                    parse_table_string_buffer.push_str(".");
                }

                _ => {
                    // println!("{:?}", rule_element);
                    panic!("[ERR] Unhandled rule_element: {:?}!", rule_element);
                }
            }

            match parse_table_cell {

                ParseTableCell::Shift(state_id) => {
                    // println!("Shift {}", state_id);

                    // operation
                    parse_table_string_buffer.push_str("S");
                    parse_table_string_buffer.push_str(format!("{}", state_id).as_str());
                }

                ParseTableCell::Reduce(rule_id) => {
                    // println!("Reduce {}", rule_id);

                    // retrieve the state
                    let state = grammar_state_hashmap.get(&i).unwrap();

                    // retrieve the rule from the state
                    let mut found_rule = Rule::<String>::new(0);

                    let mut found = false;

                    // start search with identification rules
                    for i in 0..state.identification_rules.len() {
                        if state.identification_rules[i].id == *rule_id {
                            // DEBUG
                            if debug {
                                println!("[Parser::consume] rule: {:?}", state.identification_rules[i]);
                            }
                            found_rule = state.identification_rules[i].clone();
                            found = true;
                        }
                    }

                    if !found {
                        // now, finish the search with the normal rules
                        for i in 0..state.rules.len() {
                            if state.rules[i].id == *rule_id {
                                // DEBUG
                                if debug {
                                    println!("[Parser::consume] rule: {:?}", state.rules[i]);
                                }
                                found_rule = state.rules[i].clone();
                                found = true;
                            }
                        }
                    }

                    if found {

                        // turn rule into it's original id
                        let current_original_rule_id = found_rule.original_id;

                        // if the rule is not already contained in the set of rule
                        if !rule_ids.contains(&current_original_rule_id) {

                            rule_map.insert(current_original_rule_id, found_rule.clone());

                            // remember rule
                            rule_ids.push(current_original_rule_id);

                            // insert rule for output later
                            rules.push(found_rule.clone());
                        }

                        // operation
                        parse_table_string_buffer.push_str("R");
                        parse_table_string_buffer.push_str(format!("{}", current_original_rule_id).as_str());

                    } else {
                        panic!("Cannot find rule!");
                    }
                }

                ParseTableCell::Accept => {
                    // println!("Accept #");

                    // operation
                    parse_table_string_buffer.push_str("A");
                    parse_table_string_buffer.push_str(format!("{}", 0).as_str());
                }

                ParseTableCell::Goto(state_id) => {
                    // println!("Goto {}", state_id);

                    // operation
                    parse_table_string_buffer.push_str("G");
                    parse_table_string_buffer.push_str(format!("{}", state_id).as_str());
                }

            }

            // parse_table_string_buffer.push_str(";");
        }

        // rule element
        parse_table_string_buffer.push_str("\n");
    }
}

pub fn read_parse_table_from_csv(filename: &str,
    parse_table: &mut HashMap::<usize, HashMap::<RuleElement<String>, ParseTableCell<usize>>>)
{

    let file = File::open(filename).expect("Reading file failed!");
    let reader = BufReader::new(file);

    // DEBUG - output the lines read from the parse table file
    for line_result in reader.lines() {

        if let Ok(line) = line_result {

            // DEBUG
            // println!("{:?}", line);

            // File Format:
            //
            // <State_id>;
            // 247;COLON.R61;CLOSING_ANGULAR_BRACKET.R61;ELSE.R61;unary_operator.G79;relational_expression.G100

            let row_split: Vec<_> = line.split(';').collect();

            // DEBUG
            // println!("{:?}", row_split);

            let state_id_as_tring = row_split[0];
            let mut operations = HashMap::<RuleElement<String>, ParseTableCell<usize>>::new();

            for i in 1..row_split.len() {

                let entry_split: Vec<_> = row_split[i].split('.').collect();
                let rule_element_as_string = entry_split[0];
                let parse_table_cell_as_string = entry_split[1];

                let mut temp_rule_element = RuleElement::<String>::Terminal(String::from(""));

                // DEBUG
                // println!("{:?}", entry_split);
                // println!("{:?}", rule_element_as_string);
                // println!("{:?}", parse_table_cell_as_string);

                if rule_element_as_string == "#" {
                    temp_rule_element = RuleElement::<String>::Closure;
                } else {
                    let is_uppercase = rule_element_as_string.chars().all( |c| c.is_uppercase() || c == '_' || c == '#' );
                    if is_uppercase {
                        temp_rule_element = RuleElement::<String>::Terminal(String::from(rule_element_as_string));
                    } else {
                        temp_rule_element = RuleElement::<String>::NonTerminal(String::from(rule_element_as_string));
                    }
                }

                let mut parse_table_rule = ParseTableCell::<usize>::Accept;

                if parse_table_cell_as_string.starts_with("R") {

                    let temp = parse_table_cell_as_string[1..].parse().unwrap();
                    parse_table_rule = ParseTableCell::<usize>::Reduce(temp);

                } else if parse_table_cell_as_string.starts_with("S") {

                    let temp = parse_table_cell_as_string[1..].parse().unwrap();
                    parse_table_rule = ParseTableCell::<usize>::Shift(temp);

                } else if parse_table_cell_as_string.starts_with("G") {

                    let temp = parse_table_cell_as_string[1..].parse().unwrap();
                    parse_table_rule = ParseTableCell::<usize>::Goto(temp);

                } else {
                    parse_table_rule = ParseTableCell::<usize>::Accept;
                }

                operations.insert(temp_rule_element, parse_table_rule);
            }

            parse_table.insert(state_id_as_tring.parse().unwrap(), operations);
        }
    }
}
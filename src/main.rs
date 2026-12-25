// filename: main_driver.rs

#![allow(
dead_code,
unused_imports,
unused_must_use,
unused_variables,
unused_assignments,
non_snake_case
)]

use std::any::Any;
use std::collections::{HashMap, HashSet, BTreeSet, BTreeMap};
use std::hash::Hash;
use std::os::windows::fs::FileTypeExt;
use std::panic::AssertUnwindSafe;
use std::process::Command;
use std::{
    sync::atomic::{AtomicUsize, Ordering}
};
use std::{env, fs};
use std::fs::File;
// use std::borrow::BorrowMut; // DO NOT IMPORT THIS! https://www.reddit.com/r/rust/comments/1cbsbdu/how_to_get_value_out_of_an_rcrefcell/

use std::time::Instant;

use std::io::BufReader;
use std::io::BufRead;
use std::io::BufWriter;
use std::io::Write;

use std::rc::Rc;
use std::cell::RefCell;

use crate::c_ast::ast_node_id_counter::AST_NODE_ID_COUNTER;
use crate::common::data_type::DataType;
use crate::common::struct_decl::StructDecl;
use crate::parser::rule::read_rule_map;
use crate::parser::rule::serialize_rules;

mod common;
use crate::common::variable_naming_source::VariableNamingSource;
use crate::common::symbol_table::{self, SymbolTable};
use crate::common::file_handling::write_string_to_file;

mod regex;
use crate::preprocessor::define_mode::DefineMode;
use crate::preprocessor::define_symbol::{self, DefineSymbol};
use crate::preprocessor::preprocessor::{PpiIncludeMode, Preprocessor, print_arena_dot};
use crate::preprocessor::preprocessor_operating_mode::PreprocessorOperatingMode::{DefineIfcOrDefinition, Normal};
use crate::regex::infix_postfix_converter::InfixPostfixConverter;
use crate::regex::regex_building_block::RegexBuildingBlock;
use crate::regex::arena::{Arena, VisitMode, recurse_arena, recurse_arena_dot};
use crate::regex::arena::NodeId;
use crate::regex::arena::Node;
use crate::regex::enfa::Input;
use crate::regex::enfa::Fragment;
use crate::regex::enfa::EpsilonNfa;
use crate::regex::enfa::State;
use crate::regex::enfa::enfa_serialize;
use crate::regex::enfa::enfa_deserialize;

mod parser;
use crate::parser::parser::ParseTableCell;
use crate::parser::parser::Transition;
use crate::parser::parser::Parser;
use crate::parser::parser::DebugNode;
use crate::parser::rule::Rule;
use crate::parser::rule::RuleElement;
use crate::parser::propagation::perform_propagation;
use crate::parser::first::compute_first_original;
use crate::parser::build_parse_table::build_parse_table;
use crate::parser::parser::output_parse_table_to_csv;
use crate::parser::parser::read_parse_table_from_csv;
use crate::parser::perform_lalr_1::perform_lalr_1;
use crate::parser::nullable_sets::compute_nullable_sets;
use crate::parser::validate_grammar::validate_grammar;
use crate::parser::print_rules::print_rules;

mod lexer;
use crate::lexer::lexer::{Lexer, Token};

use crate::example_lexers::preprocessor_lexer::PP_BACKSLASH_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_IDENTIFIER_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_IFDEF_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_IFNDEF_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_WHITESPACE_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_SINGLELINE_COMMENT_START_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_MULTILINE_COMMENT_START_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_MULTILINE_COMMENT_END_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_NEWLINE_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_DEFINE_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_UNDEF_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_IF_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_ELIF_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_ELSE_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_ENDIF_TOKEN_ID;

use crate::example_lexers::preprocessor_lexer::PP_OPENING_BRACKET_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_CLOSING_BRACKET_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_CLOSED_BRACKET_PAIR_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_PRAGMA_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_ELLIPSIS_TOKEN_ID;

use crate::example_lexers::preprocessor_lexer::PP_PPF_DEFINED_TOKEN_ID;
use crate::example_lexers::preprocessor_lexer::PP_EXCLAMATION_MARK_TOKEN_ID;

mod example_lexers;
use crate::example_lexers::c_lexer::produce_c_lexer;
use crate::example_lexers::preprocessor_lexer::produce_preprocessor_lexer;

mod example_grammars;
use crate::example_grammars::c_full::produce_grammar_c_full;
use crate::example_grammars::c_full_if_else::produce_grammar_c_full_if_else;
use crate::example_grammars::c_full_if_else_2::produce_grammar_c_full_if_else_2;
use crate::example_grammars::c_full_if_else_3::produce_grammar_c_full_if_else_3;
use crate::example_grammars::c_full_if_else_4::produce_grammar_c_full_if_else_4;
use crate::example_grammars::c_full_5::produce_grammar_c_full_5;
use crate::example_grammars::left_recursive::produce_grammar_left_recursive;
use crate::example_grammars::grammar_1::produce_grammar_1;
use crate::example_grammars::grammar_2::produce_grammar_2;
use crate::example_grammars::grammar_3::produce_grammar_3;
use crate::example_grammars::grammar_4::produce_grammar_4;
use crate::example_grammars::grammar_5::produce_grammar_5;
use crate::example_grammars::grammar_6::produce_grammar_6;

use crate::RuleElement::Terminal;

mod example_input;
use crate::example_input::input::provide_sourcode_input;

mod c_ast;
use crate::c_ast::ast_node::AstNode;
use crate::c_ast::ast_node::AstNodeType;
use crate::c_ast::identifier_resolution_visitor::IdentifierResolutionVisitor;
use crate::c_ast::type_checking_visitor::TypeCheckingVisitor;

mod tacky;
use crate::tacky::tacky::Instruction;
use crate::tacky::tacky_visitor::TackyVisitor;
use crate::tacky::tacky::Program;
use crate::tacky::tacky::print_tacky_program;

mod asm_ast;
use crate::asm_ast::asm_ast::AsmAstProgram;
use crate::asm_ast::tacky_to_intermediate_asm_conversion_visitor::TackyToIntermediateAsmConversionVisitor;
use crate::asm_ast::asm_ast_fixup_visitor::AsmAstFixupVisitor;
use crate::asm_ast::asm_ast_gas_emitter_visitor::AsmAstGASEmitterVisitor;
use crate::asm_ast::asm_ast_masm_emitter_visitor::AsmAstMasmEmitterVisitor;
use crate::asm_ast::asm_ast::print_intermediate_asm_ast_program;

mod preprocessor;
use crate::preprocessor::expression_parser::{self, ExpressionParser};
use crate::preprocessor::preprocessor_operating_mode::{self, PreprocessorOperatingMode};

// const BASE_PATH: &'static str = "C:\\Users\\U5353\\source\\repos\\x64_test\\";
const BASE_PATH: &'static str = "build/";

// https://stackoverflow.com/questions/32935808/generate-sequential-ids-for-each-instance-of-a-struct
static RULE_COUNTER: AtomicUsize = AtomicUsize::new(0);
static STATE_COUNTER: AtomicUsize = AtomicUsize::new(0);

static REGENERATE_LEXER_PARSER: bool = !true;

pub fn print_ast(program_ast_node_id: &usize,
    node_map: &Box<HashMap::<usize, AstNode>>,
    filename: &str)
{
    let debug = false;

    // println!("");
    // println!("---------------------------------------------------------------------------------");
    // println!("{{");
    // println!("\"function_definitions\": [");
    // program_ast_node.pretty_print_ast_json();
    // println!("]");
    // println!("}}");
    // println!("---------------------------------------------------------------------------------");

    // DEBUG
    if debug {
        println!("");
        println!("---------------------------------------------------------------------------------");
    }

    let mut ast_string_buffer = String::from("");

    // serialize the AST into .dot graphviz format
    ast_string_buffer.push_str("digraph {\n");
    if let Some(body_ast_node) = node_map.get(&program_ast_node_id) {
        body_ast_node.pretty_print_ast_dot(&mut ast_string_buffer, &node_map);
    }
    ast_string_buffer.push_str("}");

    // DEBUG - print AST dot to console
    // let output_ast_as_dot_to_console: bool = true;
    let output_ast_as_dot_to_console: bool = false;
    if output_ast_as_dot_to_console {
        println!("{}", ast_string_buffer);
    }

    // DEBUG - print AST dot to dot file (before variable replacement)
    let output_abstract_syntax_tree_as_dot_to_file: bool = true;
    // let output_abstract_syntax_tree_as_dot_to_file: bool = false;
    if output_abstract_syntax_tree_as_dot_to_file {

        // https://dreampuf.github.io/GraphvizOnline

        // 1. Create or overwrite the file
        let file = File::create(filename).expect("Create file failed!");

        // 2. Wrap the file in a BufWriter
        let mut writer = BufWriter::new(file);

        // 3. Write data
        write!(writer, "{}", ast_string_buffer);

        // 4. Explicitly flush the remaining data to disk
        writer.flush().expect("flush failed!");
    }

    if debug {
        println!("---------------------------------------------------------------------------------");
    }
}

#[derive(Clone, Debug)]
struct PpIfFrame {
    pub output_enabled:bool,
    pub if_statement_already_enabled:bool,
}

impl PpIfFrame {
    pub fn new() -> PpIfFrame {
        PpIfFrame {
            output_enabled: true,
            if_statement_already_enabled: false,
        }
    }
}

const INPUT_FILENAME_PARAM_NAME: &'static str = "-i";

fn define_standard_types(type_system: &mut HashMap::<String, DataType>)
{
    // int             DataType::DataTypeInt

    // uint            DataType::DataTypeUnsignedInt
    // unsigned int    DataType::DataTypeUnsignedInt

    // char            DataType::DataTypeChar
    // unsigned char   DataType::DataTypeUnsignedChar

    // short           DataTypeShort

    // long            DataTypeLong

    // ulong           DataType::DataTypeUnsignedLong
    // unsigned long   DataType::DataTypeUnsignedLong

    // float           DataTypeFloat

    // double          DataType::DataTypeDouble

    // void            DataType::DataTypeVoid

    // 1 Byte
    type_system.insert("char".to_string(), DataType::DataTypeChar);
    type_system.insert("signed char".to_string(), DataType::DataTypeChar);
    type_system.insert("uchar".to_string(), DataType::DataTypeUnsignedChar);
    type_system.insert("unsigned char".to_string(), DataType::DataTypeUnsignedChar);

    // 2 Byte
    type_system.insert("short".to_string(), DataType::DataTypeShort);
    type_system.insert("signed short".to_string(), DataType::DataTypeShort);
    type_system.insert("ushort".to_string(), DataType::DataTypeUnsignedShort);
    type_system.insert("unsigned short".to_string(), DataType::DataTypeUnsignedShort);

    // Windows: 4 Byte, Linux: 4 Byte
    type_system.insert("int".to_string(), DataType::DataTypeInt);
    type_system.insert("signed int".to_string(), DataType::DataTypeInt);
    type_system.insert("uint".to_string(), DataType::DataTypeUnsignedInt);
    type_system.insert("unsigned int".to_string(), DataType::DataTypeUnsignedInt);

    // Windows: 4 Byte, Linux: 8 Byte
    type_system.insert("long".to_string(), DataType::DataTypeLong);
    type_system.insert("signed long".to_string(), DataType::DataTypeLong);
    type_system.insert("ulong".to_string(), DataType::DataTypeUnsignedLong);
    type_system.insert("unsigned long".to_string(), DataType::DataTypeUnsignedLong);

    // long long ???

    type_system.insert("float".to_string(), DataType::DataTypeFloat);
    type_system.insert("double".to_string(), DataType::DataTypeDouble);

    type_system.insert("void".to_string(), DataType::DataTypeVoid);

    // should be _Bool, but everything is converted to lowercase during type system lookup
    type_system.insert("_bool".to_string(), DataType::DataTypeBool);
    type_system.insert("_Bool".to_string(), DataType::DataTypeBool);
}

fn main() {

    // //let x: f32 = 123.45;
    // let x: f32 = 3.141592653589793;
    // let bits_hex = format!("{:08X}", x.to_bits());
    // println!("bits_hex: {}", bits_hex);
    // // result: 123.45 == 42F6E666
    // // result: PI == 40490FDB
////
    // let d: f64 = 7.25;
    // //let d: f64 = 3.141592653589793;
    // let d_bits_hex = format!("{:016X}", d.to_bits());
    // println!("d_bits_hex: {}", d_bits_hex);
    // // result: 401D000000000000

    // println!("start");

    let debug = false;

    let args: Vec<String> = env::args().collect();

    // DEBUG
    if debug {
        println!("{:?}", args);
    }

    let mut command_line_param_input_filename = String::new();
    let mut has_command_line_param_input_filename = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            INPUT_FILENAME_PARAM_NAME => {
                // the filename parameter -i mandates that the next
                // parameter is the path to the file to compile
                i = i + 1;
                // DEBUG
                if debug {
                    println!("InputFile: '{}'", args[i]);
                }
                // store the input file
                command_line_param_input_filename = args[i].clone();
                // change internal state so that the input file from the
                // command line parameter is processed over the default
                // scratchpad_0.pp file
                has_command_line_param_input_filename = true;
            }
            _ => {
                panic!("Unknown paramter: {}", &args[i]);
            }
        }
        i = i + 1;
    }

    let mut parse_table = HashMap::<usize, HashMap::<RuleElement<String>, ParseTableCell<usize>>>::new();

    // You only need to generate the LALR_1 parser if you have not done so before
    // or if you have changed the grammar. Otherwise, the application will read the generated
    // parse table and rules from the files parse_table.txt and rule_table.txt
    //
    // https://jsmachines.sourceforge.net/machines/lalr1.html
    //

    // let generate_lalr_1 = true;
    //let generate_lalr_1 = false;
    let generate_lalr_1 = REGENERATE_LEXER_PARSER;
    if generate_lalr_1 {

        let mut grammar_rules = Vec::<Rule<String>>::new();

        //
        // Select one of the Grammars
        //

        // let g_result = produce_grammar_1(&mut grammar_rules); // has epsilon rules (wont work)
        // let g_result = produce_grammar_2(&mut grammar_rules);
        // let g_result = produce_grammar_3(&mut grammar_rules); // shows # is not propagated
        // let g_result = produce_grammar_4(&mut grammar_rules);
        // let g_result = produce_grammar_5(&mut grammar_rules);
        // let g_result = produce_grammar_6(&mut grammar_rules); // contains arrows that point backwords
        // let g_result = produce_grammar_c_full(&mut grammar_rules);
        // let g_result = produce_grammar_c_full_if_else(&mut grammar_rules);
        // let g_result = produce_grammar_c_full_if_else_2(&mut grammar_rules);
        // let g_result = produce_grammar_c_full_if_else_3(&mut grammar_rules);
        // let g_result = produce_grammar_c_full_5(&mut grammar_rules);
        // let g_result = produce_grammar_left_recursive(&mut grammar_rules);
        let g_result = produce_grammar_c_full_if_else_4(&mut grammar_rules);

        let rule_1 = g_result.0;
        let augmented_start_symbol = g_result.1;

        //
        // Validate the Grammar
        //

        validate_grammar(&mut grammar_rules);

        //
        // Print all Rules (in the order in which they use each other)
        //

        print_rules(grammar_rules.clone(), &rule_1);

        //
        // Build Nullable Set
        //

        let mut nullable = BTreeMap::<RuleElement::<String>, bool>::new();
        compute_nullable_sets(&mut grammar_rules, &mut nullable);

        //
        // Build First Set
        //

        let mut first = BTreeMap::<RuleElement::<String>, Vec::<RuleElement::<String>>>::new();
        compute_first_original(&grammar_rules, &nullable, &mut first);

        if !debug {
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
            println!("LALR(1) generation channel algorithm starts                                      ");
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
        }

        let mut rule_ids = Vec::<usize>::new();
        let mut rule_id_to_state_id_map = HashMap::<usize, usize>::new();
        let mut rule_channel_map = HashMap::<usize, Vec::<Transition<String>>>::new();

        let mut grammar_state_hashmap = perform_lalr_1(&rule_1,
            &mut rule_ids,
            &mut rule_id_to_state_id_map,
            &mut rule_channel_map,
            &grammar_rules,
            &first,
            &nullable);

        if !debug {
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
            println!("LALR(1) generation channel algorithm starts done.                                ");
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
        }

        //
        // Propagation Cycles
        //

        if debug {
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
            println!("Propagation Cycles                                                               ");
            println!(">>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>");
        }
        perform_propagation(&rule_ids,
            &rule_id_to_state_id_map,
            &rule_channel_map,
            &mut grammar_state_hashmap);

        if debug {
            println!("+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++");
        }

        if !debug {
            println!("");
            println!("*********************************************************************************");
            println!("Propagation Cycles                                                               ");
            println!("RESULT - FINISHED - READY - RESULT - FINISHED - READY - RESULT - FINISHED - READY");
            println!("*********************************************************************************");
        }

        //
        // DEBUG - print all states for comparison with online tools (e.g. https://cyberzhg.github.io/parsing-toys/tools/cfg_lalr1.html)
        //

        let debug_grammar_states = !true;
        if debug_grammar_states {
            // DEBUG output all states - inb4 huge wall of text incoming!
            for (key, value) in &grammar_state_hashmap {
                println!("");
                println!("{} / {:?}", key, value);
                println!("");
            }
        }

        //
        // Building the Parse Table from the LALR(1) DFA
        //

        if !debug {
            println!("");
            println!("*********************************************************************************");
            println!("Building the Parse Table from the LALR(1) DFA                                    ");
            println!("*********************************************************************************");
        }

        build_parse_table(&mut parse_table,
            &mut grammar_state_hashmap,
            &rule_channel_map,
            &augmented_start_symbol,
            &rule_id_to_state_id_map);

        if !debug {
            println!("*********************************************************************************");
            println!("Building the Parse Table from the LALR(1) DFA done.");
            println!("*********************************************************************************");
        }

        //
        // output parse table into CSV file
        //

        let mut rule_map = BTreeMap::<usize, Rule<String>>::new();
        let mut parse_table_string_buffer = String::new();
        let mut rules = Vec::<Rule::<String>>::new();
        let mut rule_ids = Vec::<usize>::new();
        output_parse_table_to_csv(&mut parse_table_string_buffer,
            &parse_table, &grammar_state_hashmap, &mut rules, &mut rule_ids, &mut rule_map);
        write_string_to_file("temp_toolchain/parse_table.txt", &parse_table_string_buffer);

        //
        // output rule table into file
        //

        // sort rules by rule-id
        rules.sort_by_key(|r| r.original_id);

        let mut rules_string_buffer = String::new();
        serialize_rules(&rules, &mut rules_string_buffer);
        write_string_to_file("temp_toolchain/rule_table.txt", &rules_string_buffer);
    }

    //
    // reading back the rule_map (!= Parse Table) from file.
    //
    // The rule map contains all rules from the grammar including the rule's id.
    // The rule map is generated by the LALR(1) generator from the original grammar definition.
    //
    // If the user decides to not run the LALR(1) generator but if they load
    // a pre-generated parse-table from a earlier LALR(1) generator-run, which
    // has been persisted to a file, then there is no parse table!
    //
    // This is the reason why in addition to the parse-table itself, the rule-map
    // needs to be also serialized and deserialized when skipping LALR(1) generation!
    //

    if debug {
        println!("");
        println!("*********************************************************************************");
        println!("Reading back the rule_map from file                                              ");
        println!("*********************************************************************************");
    }

    let mut rule_map = BTreeMap::<usize, Rule<String>>::new();
    let rule_map_filename = "temp_toolchain/rule_table.txt";
    read_rule_map(rule_map_filename, &mut rule_map);

    if debug {
        println!("*********************************************************************************");
    }

    //
    // reading back pregenerated parse table from file
    //

    if debug {
        println!("");
        println!("*********************************************************************************");
        println!("Reading back the parse table from file                                           ");
        println!("*********************************************************************************");
    }

    parse_table.clear();
    read_parse_table_from_csv("temp_toolchain/parse_table.txt", &mut parse_table);

    if debug {
        println!("*********************************************************************************");
    }

    //
    // Build the Lexer
    //

    if debug {
        println!("");
        println!("*********************************************************************************");
        println!("Building the Lexer (This may take some time ...) or loading Lexer from file.     ");
        println!("*********************************************************************************");
    }

    let temp_q0 = State::new(0);
    let mut lexer_dfa = EpsilonNfa::new(temp_q0);

    let generate_lexer = REGENERATE_LEXER_PARSER;
    if generate_lexer {
        lexer_dfa = produce_c_lexer();
        // store into file
        enfa_serialize(&mut lexer_dfa, "temp_toolchain/enfa.txt");
    } else {
        // load from file
        enfa_deserialize(&mut lexer_dfa, "temp_toolchain/enfa.txt");
    }

    if debug {
        println!("*********************************************************************************");
    }

    //
    // Build the Preprocessor Lexer
    //

    if debug {
        println!("");
        println!("*********************************************************************************");
        println!("Building the Preprocessor Lexer (This may take some time ...).                   ");
        println!("Or loading the Preprocessor Lexer from file.                                     ");
        println!("*********************************************************************************");
    }

    let preprocessor_temp_q0 = State::new(0);
    let mut preprocessor_dfa = EpsilonNfa::new(preprocessor_temp_q0);

    let generate_preprocessor_lexer = REGENERATE_LEXER_PARSER;
    if generate_preprocessor_lexer {
        preprocessor_dfa = produce_preprocessor_lexer();
        // store into file
        enfa_serialize(&mut preprocessor_dfa, "temp_toolchain/preprocessor_enfa.txt");
    } else {
        // load from file
        enfa_deserialize(&mut preprocessor_dfa, "temp_toolchain/preprocessor_enfa.txt");
    }

    if debug {
        println!("*********************************************************************************");
    }

    if debug {
        println!("*********************************************************************************");
        println!("Building the Preprocessor Lexer done.                                            ");
        println!("*********************************************************************************");
    }

    // static TEST_PREPROCESSOR_TREE_CONVERSION: bool = true;
    static TEST_PREPROCESSOR_TREE_CONVERSION: bool = false;
    if TEST_PREPROCESSOR_TREE_CONVERSION {

        println!("x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x");

        // let data = String::from("a+b");
        // let data = String::from("a * (b + c)");
        // let data = String::from("(a + b) * c");

        // let data = String::from("_SAL2_Source_(a, b, c)");
        // let data = String::from("_SAL2_Source_(_In_reads_or_z_opt_, (size), c");
        // let data = String::from("_SAL2_Source_(_In_reads_or_z_opt_, (size), c)");
        // let data = String::from("_SAL2_Source_(_In_reads_or_z_opt_, (size), c d");
        // let data = String::from("_SAL2_Source_(_In_reads_or_z_opt_, (size), c d)");

        //let data = String::from("_SAL2_Source_(_In_reads_or_z_opt_, (size), c _When_(_String_length_(_Curr_) < (size), _Pre_z_))");
        let data = String::from("_SAL2_Source_(
            _In_reads_or_z_opt_,
            (size),
            _In_opt_     _When_(_String_length_(_Curr_) < (size), _Pre_z_)     _When_( _String_length_(_Curr_) >= (size), _Pre1_impl_(__count_impl(size)) )
        )");

        //let data = String::from("_When_(_String_length_(_Curr_) < (size), _Pre_z_)");
        // let data = String::from("_When_( _String_length_(_Curr_) >= (size), _Pre1_impl_(__count_impl(size)) )");

        // let data = String::from("__count_impl(size) token_1");
        // let data = String::from("__count_impl(size) __count_impl(size)");
        // let data = String::from("_When_(_String_length_(_Curr_) < (size), _Pre_z_) _When_( _String_length_(_Curr_) >= (size), _Pre1_impl_(__count_impl(size)) )");

        // let data = String::from("_In_opt_ _When_");
        // let data = String::from("_In_opt_ _When_(");
        // let data = String::from("_In_opt_ _When_(_String_length_");
        // let data = String::from("_In_opt_ _When_(_String_length_(");
        // let data = String::from("_In_opt_ _When_(_String_length_(_Curr_");
        // let data = String::from("_In_opt_ _When_(_String_length_(_Curr_)");
        // let data = String::from("_In_opt_ _When_(_String_length_(_Curr_) <");
        // let data = String::from("_In_opt_ _When_(_String_length_(_Curr_) < (size)");
        // let data = String::from("_In_opt_     _When_(_String_length_(_Curr_) < (size), _Pre_z_)");

        // let data = String::from("_In_opt_     _When_(_String_length_(_Curr_) < (size), _Pre_z_)   token_1 token_2");

        // let data = String::from("token_1 token_2");
        // let data = String::from("token_1 token_2 token_3 token_4 token_5");

        // let data = String::from("_In_opt_     _When_");
        // let data = String::from("_In_opt_     _When_(");
        // let data = String::from("_In_opt_     _When_() Ende");
        // let data = String::from("_In_opt_     _When_(_String_length_(_Curr_))");
        // let data = String::from("_In_opt_     _When_(_String_length_(_Curr_) < (size), _Pre_z_)");
        // let data = String::from("_In_opt_     _When_(_String_length_(_Curr_) < (size), _Pre_z_) token_1 token_2");

        // let data = String::from("_GrouP_(annotes _SAL_nop_impl_");
        // let data = String::from("_GrouP_(annotes _SAL_nop_impl_)");
        // let data = String::from("_SA_annotes3(SAL_name, #Name, \"\", \"2\") _GrouP_(annotes _SAL_nop_impl_)");

        // let data = String::from("(ADD(7, 8) + 2 + 3)");
        // let data = String::from("(x + y)");
        // let data = String::from("(EXPR_A * 4)");

        // MACRO(val_a_1 val_a_2, val_b, val_c)
        //let data = String::from("MACRO");
        // let data = String::from("MACRO(val_a_1 val_a_2)");
        // let data = String::from("MACRO(val_a_1 val_a_2,");
        // let data = String::from("MACRO(val_a_1 val_a_2, val_b");
        // let data = String::from("MACRO(val_a_1 val_a_2, val_b)");

        // let data = String::from("MACRO(val_a_1, val_b)");

        let data = String::from("__DEFINE_CPP_OVERLOAD_STANDARD_FUNC_0_0(
        _Success_(return != 0)
        wchar_t*, __RETURN_POLICY_DST, _ACRTIMP, _wtmpnam,
        _Pre_maybenull_ _Always_(_Post_z_), wchar_t, _Buffer
        )");

        // create a lexer which returns the required token for preprocessing
        // the underlying input file into an output file
        let lexer_debug: bool = false;
        let lexer_token_debug: bool = false;
        let mut preprocessor_lexer: Lexer = Lexer::new(data,
            &preprocessor_dfa,
            lexer_debug,
            lexer_token_debug);
        preprocessor_lexer.file = String::from("dummy_file"); // dummy file
        preprocessor_lexer.line = 1; // dummy line

        let mut expression_parser = ExpressionParser::new();

        for token in preprocessor_lexer {
            expression_parser.process_token(token);
        }

        // //
        // // insert another token without using the lexer for testing
        // //

        // let mut token: Token = Token::new();
        // token.text = String::from("text");
        // token.token_id = PP_IDENTIFIER_TOKEN_ID;

        // expression_parser.process_token(token);

        // DEBUG
        let root_id = expression_parser.arena.find_root();
        //print_arena_dot_mark(&expression_parser.arena, root_id, expression_parser.ptr_node_id.index);
        print_arena_dot(&expression_parser.arena, root_id);

        println!("x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x+x");
    }

    // Process some input for the preprocessor
    //
    //

    let mut input_tuple = (String::new(), String::new());

    if has_command_line_param_input_filename {
        // command line has input file parameter. Use it with priority over other input

        let str: String = fs::read_to_string(&command_line_param_input_filename)
            .expect(format!("file '{:?}' cannot be read!", &command_line_param_input_filename).as_str());
        // str.push('\n');
        // str.push(' ');
        input_tuple = ( str.to_string(), command_line_param_input_filename.clone() )
    } else {
        // application code defines input file

        // ( str, filename )
        input_tuple = provide_sourcode_input();
    }

    // DEBUG
    if debug {
        println!("");
        println!("");
        println!("Input:\n{}", input_tuple.0); // text data
        println!("Filename:\n{}", input_tuple.1); // filename
    }

    // let mut include_path: Vec<String> = Vec::<String>::new();
    // include_path.push(String::from("C:\\Program Files (x86)\\Windows Kits\\10\\Include\\10.0.26100.0\\ucrt"));
    // include_path.push(String::from("C:\\Program Files (x86)\\Windows Kits\\10\\Include\\10.0.26100.0\\shared"));
    // include_path.push(String::from("C:\\Program Files (x86)\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Tools\\MSVC\\14.44.35207\\include"));

    let mut include_path: Vec<String> = Vec::<String>::new();
    include_path.push(String::from("res\\libc"));

    let mut preprocessor: Preprocessor = Preprocessor::new(
            &preprocessor_dfa, &include_path, input_tuple.1);

    let use_preprocessor = true;
    // let use_preprocessor = false;
    if use_preprocessor {

        //
        // Driving the preprocessor against input
        //

        if debug {
            println!("");
            println!("*********************************************************************************");
            println!("Driving the preprocessor against input ...                                       ");
            println!("*********************************************************************************");
        }

        // 1. Create or overwrite the file
        let preprocessed_file = File::create("build/preprocessed.c").expect("Create file failed!");

        // 2. Wrap the file in a BufWriter
        let mut writer = BufWriter::new(preprocessed_file);

        //
        // START TIME - PREPROCESSOR
        //
        if debug {
            println!("START - PREPROCESSOR ...");
        }

        let now = Instant::now();

        // Next Steps:
        // - build a data store to house definitions
        // - replace definitions in plain text
        // - process #if, parse AST, evaluate AST
        // - organize if-stack
        // - combine the preprocessor and the lexer
        // - check if the lexer still works after all the changes
        // - turn off the regeneration of the preprocessor_lexer in main()

        let mut defined_symbol_map: HashMap<String, DefineSymbol> = HashMap::<String, DefineSymbol>::new();

        preprocessor.process(&mut writer, &mut defined_symbol_map);
        write!(writer, "\n");

        //
        // STOP TIME - PREPROCESSOR
        //

        let elapsed = now.elapsed();
        if debug {
            println!("STOP TIME - PREPROCESSOR. Elapsed: {:.2?}", elapsed);
        }

        //
        // DEBUG output all preprocessor symbols
        //

        if debug {
            println!("pp pp pp pp pp pp pp pp pp   preprocessor symbols  pp pp pp pp pp pp pp pp pp pp");
            for (key, value) in defined_symbol_map.into_iter() {
                println!("{} / {}", key, value);
            }
            println!("pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp pp");
        }

        // DEBUG
        // expression_parser.print_dot();
        // expression_parser.print_console();

        // 4. Explicitly flush the remaining data to disk
        writer.flush().expect("flush failed!");

        if debug {
            println!("*********************************************************************************");
        }
    }

    if debug {
        println!("*********************************************************************************");
    }

    // Process some input for the compiler
    //
    //

    // ( str, filename )
    // let input_tuple = provide_sourcode_input();
    //let filename = "res/preprocessor/scratchpad_0.pp";
    let filename = "build/preprocessed.c";
    let str: String = fs::read_to_string(filename).expect("file cannot be read!");
    let input_tuple = ( str.to_string(), filename.to_string() );

    // DEBUG
    if debug {
        println!("");
        println!("");
        println!("Input:\n{}", input_tuple.0); // text data
        println!("Filename:\n{}", input_tuple.1); // filename
    }

    // Driving the parser against input
    //
    //

    if debug {
        println!("");
        println!("*********************************************************************************");
        println!("Driving the parser against input                                                 ");
        println!("*********************************************************************************");
    }

    // https://cyberzhg.github.io/parsing-toys/tools/cfg_lalr1.html (do not add a rule S' -> S into the webapp)
    // https://jsmachines.sourceforge.net/machines/lalr1.html (Add augmented start rule)

    // How to drive the parser:
    //
    // The parser starts in the start state S' (= state-id 0)
    // When the parser sees a nonterminal in a state, it will consult the parse table.
    //
    // If the ACTION is shift(x), the nonterminal is placed on to the stack and
    // the parser enters state-id x.
    //
    // If the ACTION is a reduce(x),
    //      - the rule is retrieved,
    //      - the symbols on the RHS of the rule are popped from the stack
    //      - the rule's LHS is pushed onto the stack
    //      - the parser enters state-id x
    //
    // If the ACTION is a GOTO(x), the parser enters state-id x.
    //
    // If the parser enters the ACCEPT state, then parsing stops successfully.

    let file_content = input_tuple.0.clone();

    // Type System
    //
    //

    // the type system. Mapping from type name to DataType
    let mut type_system = HashMap::<String, DataType>::new();

    define_standard_types(&mut type_system);

    let type_system_rc_1 = Rc::new(RefCell::new(type_system)); // parser
    let type_system_rc_22 = type_system_rc_1.clone(); // type checking visitor
    let type_system_rc_2 = type_system_rc_1.clone(); // tacky visitor
    let type_system_rc_3 = type_system_rc_1.clone(); // AsmAstFixupVisitor
    let type_system_rc_4 = type_system_rc_1.clone(); // computing layouts of structs
    let type_system_rc_5 = type_system_rc_1.clone(); // for TackyToIntermediateAsmConversionVisitor
    let type_system_rc_6 = type_system_rc_1.clone(); // for TackyToIntermediateAsmConversionVisitor
    let type_system_rc_99 = type_system_rc_1.clone(); // debug output

    // Convert symbol table into cell ref
    //
    //

    let symbol_table = SymbolTable::new();
    let symbol_table_rc_1 = Rc::new(RefCell::new(symbol_table)); // TypeCheckingVisitor
    let symbol_table_rc_22 = symbol_table_rc_1.clone(); // IdentifierResolutionVisitor
    let symbol_table_rc_2 = symbol_table_rc_1.clone(); // TackyVisitor
    let symbol_table_rc_3 = symbol_table_rc_1.clone(); // AsmAstFixupVisitor
    let symbol_table_rc_4 = symbol_table_rc_1.clone(); // TackyToIntermediateAsmConversionVisitor
    let symbol_table_rc_5 = symbol_table_rc_1.clone(); // used for printing
    let symbol_table_rc_6 = symbol_table_rc_1.clone();

    // init
    let mut parser: Parser<String>
        = Parser::<String>::new(parse_table, type_system_rc_1, symbol_table_rc_6);

    let lexer_debug: bool = false;
    let lexer_token_debug: bool = false;
    let mut lexer: Lexer = Lexer::new(file_content, &lexer_dfa, lexer_debug, lexer_token_debug);

    let mut step: usize = 1;

    let mut current_character: char = 'x';

    let mut node_map = Box::new(HashMap::<usize, AstNode>::new());

    // DOT Graph
    //
    // DEBUG outputting parse tree as DOT graph
    //
    //

    let mut debug_node_string_buffer = String::from("");
    let mut debug_node_stack = Vec::<DebugNode>::new();

    // build the root node which is of type program
    let program_ast_node_id = AST_NODE_ID_COUNTER.fetch_add(1, Ordering::SeqCst);
    let mut program_ast_node: AstNode = AstNode::new(program_ast_node_id);

    // Feed the input source code to the lexer
    //
    //

    // TODO: write line and file into the token before passing it to the parser
    // so that the parser has line and file information

    let mut line_number: usize = 1;

    for character in input_tuple.0.chars() {

        current_character = character;

        lexer.consume_character(
            current_character,
            &mut step,
            &mut parser,
            &rule_map,
            &mut debug_node_string_buffer,
            &mut debug_node_stack,
            &input_tuple.1,
            line_number,
            &mut node_map
        );

        if character == '\n' {
            line_number = line_number + 1;
        }
    }

    // provide EOI (End of Input) to the parser
    lexer.parser_provide_input(
        &mut parser,
        &mut step,
        &rule_map,
        &RuleElement::Closure, // EOF
        &mut debug_node_string_buffer,
        &mut debug_node_stack,
        &mut node_map,
        &input_tuple.1.clone(),
        line_number,
    );

    // print the parse tree to a dot file for online debugging
    // (https://dreampuf.github.io/GraphvizOnline)
    //
    //

    // let output_parse_tree_as_dot_to_console: bool = true;
    let output_parse_tree_as_dot_to_console: bool = false;
    if output_parse_tree_as_dot_to_console {
        println!("");
        println!("https://dreampuf.github.io/GraphvizOnline");
        println!("");
        println!("digraph {{");
        print!("{}", debug_node_string_buffer);
        println!("}}");
        println!("");
    }

    // Lexing and parsing is done.
    // Parse tree is created.
    // Abstract syntax tree is created.
    // Enum options are inserted into the symbol table as constant integers
    //
    //

    // DEBUG output symbol table after parsing
    //
    //

    // DEBUG
    if debug {
        println!("\n\n");
        println!("[main] Symbol table after lexing / parsing:");
        symbol_table_rc_5.borrow().print_symbol_table();
        println!("\n\n");
    }

    // DEBUG output parse tree
    //
    //

    let output_parse_tree_as_dot_to_file: bool = true;
    // let output_parse_tree_as_dot_to_file: bool = false;
    if output_parse_tree_as_dot_to_file {

        // 1. Create or overwrite the file
        let file = File::create("dot\\parse_tree.dot").expect("Create file failed!");

        // 2. Wrap the file in a BufWriter
        let mut writer = BufWriter::new(file);

        // 3. Write data
        write!(writer, "{}", "digraph {");
        write!(writer, "{}", debug_node_string_buffer);
        write!(writer, "{}", "}");

        // 4. Explicitly flush the remaining data to disk
        writer.flush().expect("flush failed!");
    }

    // DEBUG
    // parser.print_ast_stack(&node_map);
    // ASSERT: ast_stack needs to be empty. All nodes are processed
    // assert_eq!(parser.ast_stack.len(), 0);

    // Finalize AST
    //
    //

    if parser.construct_ast {

        // build the root node which is of type program
        program_ast_node.node_type = AstNodeType::Program;
        program_ast_node.file = input_tuple.1.clone();

        // insert all nodes into program node
        let mut done = parser.ast_stack.len() == 0;
        while !done {

            let body_ast_node_id = &parser.ast_stack.pop().unwrap();
            program_ast_node.block_items.push(body_ast_node_id.clone());

            done = parser.ast_stack.len() == 0;
        }

        // place the root-program node onto the stack
        parser.ast_stack.push(program_ast_node_id);

        node_map.insert(program_ast_node.id, program_ast_node);

        let ast_stack_root_option = parser.ast_stack.pop();

        //
        // pretty print AST (pre semantic visitor)
        //

        if let Some(ref program_ast_node_id) = ast_stack_root_option {
            print_ast(program_ast_node_id, &node_map, "dot\\abstract_syntax_tree.dot");
        }

        //
        // DEBUG - Print the TYPE-SYSTEM
        //
        if debug {
            println!("[Main] Type-System ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
            for (key, value) in type_system_rc_99.borrow().clone().into_iter() {
                println!("key: {}, \t\tvalue: {}", key, value);
            }
            println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
        }

        // PostProcessing after Parsing
        // - compute memory layouts of structs

        //
        // The following code is pure nightmare-fuel (118 octane).
        // The reason for this is that I am too confused to update
        // structs in-place in the hashmaps contained inside the
        // the refcell! How does it work?
        //
        // This code copies out the structs of the hashmap behind
        // the refcell, then computes the offsets on the copies
        // then reinserts the copied structs into the hashmap
        // which resembles an update!
        //
        // Rust is a gift which keeps on giving ...
        //

        // this vector will temporarily store all struct types
        let mut struct_decl_vector = Vec::<(String, StructDecl)>::new();

        // copy structs from the type system into the struct_decl_vector
        {
            let ts = type_system_rc_4.borrow_mut();
            for (key, value) in ts.iter() {
                match value {
                    DataType::DataTypeStruct(struct_decl) => {
                        struct_decl_vector.push((key.clone(), struct_decl.clone()));
                    }
                    _ => {
                    }
                }
            }
        }

        // use the copied structs to compute their layout.
        //
        // SideNote:
        // structs can contain other structs. This relationship
        // between structs complicates size computation. The
        // inner structs need to be computed first in order to
        // determine the size of outer structs. Also circular
        // dependencies between structs make it impossible to compute
        // a memory layout as it is impossible to reserve space
        // for inifinitly sized datastructures. Every stack item
        // has to have finite space requirements.
        {
            // println!("[Main] compute_memory_layout() ...");

            // DEBUG
            if debug {
                println!("[Main] compute_memory_layout() ...");
                println!("[Main] struct_decl_vector.len(): {}", struct_decl_vector.len());
            }

            // in case of circular dependencies between types, the loop which determines
            // their sizes will run forever. To break infinite loops, count the reps
            // and panic when the rep-budget is depleted. The budget of <loop_breaker>
            // repetitions is arbitray. If your problem requires data-structures which are
            // nested more than <loop_breaker> layers deep this compiler is not able to
            // satisfy your needs!
            let mut loop_breaker = 30;
            let mut size_done = false;
            while !size_done {

                if loop_breaker <= 0 {
                    panic!("[Main] Size of data types can not be computed! Circular data types might be present!");
                }

                // assume every size can be computed
                size_done = true;

                // DEBUG
                if debug {
                    for i in 0..struct_decl_vector.len() {
                        let ( key, struct_decl_var ) = &mut struct_decl_vector[i];
                        println!("[Main] STRUCT-DECL: '{}'", key);
                    }
                }

                for i in 0..struct_decl_vector.len() {

                    let ( key, struct_decl_var ) = &mut struct_decl_vector[i];

                    // DEBUG
                    if debug {
                        println!("[Main] compute_memory_layout() key: '{}'", key);
                    }

                    let ts = &mut type_system_rc_4.borrow_mut();

                    // pragma pack
                    let mut pragma_pack: bool = false;
                    if use_preprocessor {
                        pragma_pack = preprocessor.pragma_pack;
                    }

                    let size_computed_successfully
                        = struct_decl_var.compute_memory_layout(ts, pragma_pack);
                    if !size_computed_successfully {

                        // DEBUG
                        if debug {
                            println!("[Main] CANNOT compute_memory_layout() yet! key: {}", key);
                        }

                        // one type's size cannot be compute (nested struct? circular nested structs?)
                        // Try to just keep looping.
                        // One of the next loops will compute the size of the nested struct
                        // which makes it possible to compute the size of the struct
                        // which contains the nested struct.
                        size_done = false;
                        continue;
                    } else {
                        // DEBUG
                        if debug {
                            println!("[Main] Compute_memory_layout() OK! key: {}", key);
                        }

                        assert_ne!(struct_decl_var.size_in_byte, 0);
                    }

                    // println!("size: {}", struct_decl_var.size);
                    ts.insert(key.to_string(), DataType::DataTypeStruct(struct_decl_var.to_owned()));
                }

                loop_breaker = loop_breaker - 1;
            }

        }

        // DEBUG
        if debug {
            println!("[Main] compute_memory_layout() done.");
        }

        // update the hashmap behind the refcell by just executing
        // a completely new insert which will replace the old entries
        // by new entries that contain offsets for each field
        {
            let mut temp_entry = type_system_rc_4.borrow_mut();
            for i in 0..struct_decl_vector.len() {
                let (key, struct_decl_var) = &mut struct_decl_vector[i];
                // println!("key:'{}' value:'{:?}'", &key, struct_decl_var);
                temp_entry.insert(key.clone(), DataType::DataTypeStruct(struct_decl_var.clone()));
            }
        }

        //
        // DEBUG - Print the TYPE-SYSTEM
        //

        // DEBUG
        if debug {
            println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
            for (key, value) in type_system_rc_22.borrow().clone().into_iter() {
                println!("--");
                println!("key: {}, value: {:?}", key, value);
            }
            println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
        }

        let perform_identifier_resolution_type_checking_emit_code = true;
        // let perform_identifier_resolution_type_checking_emit_code = false;
        if perform_identifier_resolution_type_checking_emit_code {

            //
            // Semantic Analysis Stage, page 103, 174ff
            //

            if let Some(program_ast_node_id) = ast_stack_root_option {

                // rc - refcell VariableNamingSource so that the IdentifierResolutionVisitor
                // and the TackyVisitor can both use the same object
                let variable_naming_source = VariableNamingSource::new(String::from("userdef_var."));
                // duplicate the reference counting smart pointer so it can distributed to all users
                let variable_naming_source_rc_1 = Rc::new(RefCell::new(variable_naming_source));
                let variable_naming_source_rc_2 = variable_naming_source_rc_1.clone();
                let variable_naming_source_rc_3 = variable_naming_source_rc_1.clone();
                let variable_naming_source_rc_4 = variable_naming_source_rc_1.clone();

                // naming source for structures
                // structures are a separate namespace from variables and functions
                let struct_naming_source = VariableNamingSource::new(String::from("userdef_struct."));
                let struct_naming_source_rc_1 = Rc::new(RefCell::new(struct_naming_source));
                let struct_naming_source_rc_2 = struct_naming_source_rc_1.clone();
                let struct_naming_source_rc_99 = struct_naming_source_rc_1.clone();

                //
                // add initial scope for global namespace
                //

                variable_naming_source_rc_3.borrow_mut().enter_scope();
                struct_naming_source_rc_1.borrow_mut().enter_scope();












                /////////////////////////////////////////////////////////////////////////
                // [Step 1] Identifier Resolution Phase
                //
                // IdentifierResolutionVisitor
                //
                // Instead of dealing with a stack of scopes, the approach is to
                // have unique variable names in a linear namespace. To create unique
                // variable names, the compiler replaces user-defined variable names
                // by a custom string that uses an id which is incremented to create
                // unique names.
                //
                // has a reference to the VariableNamingSource which is used to
                // output unique variable names and maintains a map from user choosen
                // varible name to unique variable name.
                //
                // The VariableNamingSource also maintains a STACK of mappings
                // between user choosen varible name to unique variable name.
                // This stack of mappings is used to implement block scopes in which
                // variables can be defined and are valid only within the scope they
                // are defined in.
                //

                let mut identifier_resolution_visitor =
                    IdentifierResolutionVisitor::new(
                        variable_naming_source_rc_1,
                        struct_naming_source_rc_1,
                        symbol_table_rc_22
                    );
                identifier_resolution_visitor.visit(program_ast_node_id, &mut node_map);

                //
                // Print AST to dot after Identifier Resolution
                //

                let output_post_identifier_resolution_visitor = true;
                if output_post_identifier_resolution_visitor {
                    print_ast(&program_ast_node_id, &node_map, "dot\\abstract_syntax_tree_post_identifier_resolution.dot");
                }












                /////////////////////////////////////////////////////////////////////////
                // [Step 2] Type Checking Phase - Nora Sandler, page 178ff
                //

                //
                // Print symbol table before TypeChecking
                //

                // DEBUG
                if debug {
                    println!("\n\n");
                    println!("Symbol Table before Type Checking!");
                    symbol_table_rc_1.borrow().print_symbol_table();
                    println!("\n\n");
                }

                //
                // DEBUG - Print the TYPE-SYSTEM
                //

                if debug {
                    println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
                    for (key, value) in type_system_rc_22.borrow().clone().into_iter() {
                        println!("key: {}, \t\tvalue: {}", key, value);
                    }
                    println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
                }

                let mut type_checking_visitor = TypeCheckingVisitor::new(
                    symbol_table_rc_1,
                    type_system_rc_22);

                type_checking_visitor.visit(program_ast_node_id, &mut node_map, &DataType::DataTypeVoid);

                //
                // Print AST to dot after TypeChecking
                //

                print_ast(&program_ast_node_id, &node_map, "dot\\abstract_syntax_tree_post_type_checking.dot");

                //
                // TODO: Print symbol table after TypeChecking
                //

                //
                // Remove initial scope for global namespace
                //

                variable_naming_source_rc_3.borrow_mut().exit_scope();
                struct_naming_source_rc_99.borrow_mut().exit_scope();

                /*
                //
                // Output AST post TypeChecking
                //

                let output_post_type_checking_visitor = true;
                if output_post_type_checking_visitor {

                    let mut ast_string_buffer = String::from("");

                    ast_string_buffer.push_str("digraph {\n");
                    let program_ast_node = node_map.get(&0).unwrap();
                    program_ast_node.pretty_print_ast_dot(&mut ast_string_buffer, &node_map);
                    ast_string_buffer.push_str("}");

                    // DEBUG - print AST dot to console
                    // let output_ast_as_dot_to_console: bool = true;
                    let output_ast_as_dot_to_console: bool = false;
                    if output_ast_as_dot_to_console {
                        println!("{}", ast_string_buffer);
                    }

                    // DEBUG - print AST dot to dot file
                    let output_abstract_syntax_tree_as_dot_to_file: bool = true;
                    // let output_abstract_syntax_tree_as_dot_to_file: bool = false;
                    if output_abstract_syntax_tree_as_dot_to_file {

                        // https://dreampuf.github.io/GraphvizOnline

                        // 1. Create or overwrite the file
                        let file = File::create("dot\\abstract_syntax_tree_post_semantic.dot").expect("Create file failed!");

                        // 2. Wrap the file in a BufWriter
                        let mut writer = BufWriter::new(file);

                        // 3. Write data
                        write!(writer, "{}", ast_string_buffer);

                        // 4. Explicitly flush the remaining data to disk
                        writer.flush().expect("flush failed!");
                    }
                }
                */












                /////////////////////////////////////////////////////////////////////////
                // [Step 3] Generate TACKY (from AST)
                //

                // DEBUG
                if debug {
                    println!("\n\n");
                    println!("Symbol Table before TackyVisitor!");
                    symbol_table_rc_2.borrow().print_symbol_table();
                    println!("\n\n");
                }

                let mut tacky_visitor = TackyVisitor::new(
                    variable_naming_source_rc_2, symbol_table_rc_2, type_system_rc_2);
                tacky_visitor.program.name = String::from(input_tuple.1);

                let mut br_cnt = 0;
                tacky_visitor.visit(program_ast_node_id, &mut node_map, &String::from(""), &mut br_cnt, "", "");

                //
                // Print symbol table after TACKY conversion
                //

                // DEBUG
                if debug {
                    println!("\n\n");
                    println!("[main] Symbol Table after TACKY conversion:");
                    symbol_table_rc_5.borrow().print_symbol_table();
                    println!("\n\n");
                }

                //
                // DEBUG print TACKY statements to file
                //

                let mut string_buffer = String::from("");
                let indent = 0usize;

                print_tacky_program(&tacky_visitor.program, &mut string_buffer, indent);

                // 1. Create or overwrite the file
                let file = File::create("build/tacky.tky").expect("Create file failed!");

                // 2. Wrap the file in a BufWriter
                let mut writer = BufWriter::new(file);

                // 3. Write data
                write!(writer, "{}", string_buffer);

                // 4. Explicitly flush the remaining data to disk
                writer.flush().expect("flush failed!");

                //
                // [Step 4] Generate Intermediate/Precursory Assembler AST (from TACKY)
                //
                // Before generating ASM for a real target, this step emits intermediate ASM!
                //

                let mut tacky_to_intermediate_asm_conversion_visitor
                    = TackyToIntermediateAsmConversionVisitor::new(
                        variable_naming_source_rc_4,
                        struct_naming_source_rc_2,
                        symbol_table_rc_4,
                        type_system_rc_5
                );
                tacky_to_intermediate_asm_conversion_visitor.visit_tacky_program(&tacky_visitor.program);

                //
                // Print symbol table after Intermediate ASM conversion
                //

                // DEBUG
                if debug {
                    println!("\n\n");
                    println!("Symbol Table after Intermediate ASM conversion!");
                    symbol_table_rc_5.borrow().print_symbol_table();
                    println!("\n\n");
                }

                //
                // DEBUG: output intermedate assembler code to file pre fixup
                //

                // DEBUG: print symbol table to console
                if debug {
                    symbol_table_rc_3.borrow_mut().print_symbol_table();
                }

                let mut string_buffer = String::from("");
                let indent = 0usize;

                // print the asm_ast.intasm ast file to disk which contains
                // intermediate assembly for debugging
                print_intermediate_asm_ast_program(&tacky_to_intermediate_asm_conversion_visitor.asm_ast_program,
                    &mut string_buffer, indent);

                // 1. Create or overwrite the file
                // extension intasm == intermediate assembler code
                let file = File::create("build/asm_ast.intasm").expect("Create file failed!");

                // 2. Wrap the file in a BufWriter
                let mut writer = BufWriter::new(file);

                // 3. Write data
                write!(writer, "{}", string_buffer);

                // 4. Explicitly flush the remaining data to disk
                writer.flush().expect("flush failed!");

                //
                // [Step 5] Fixup
                //

                // DEBUG
                // println!("------------------------- Fix up Pseudo Variable -------------------------------");

                // DEBUG
                if debug {
                    symbol_table_rc_3.borrow().print_symbol_table();
                }

                let mut asm_ast_fixup_visitor = AsmAstFixupVisitor::new(
                    symbol_table_rc_3,
                    type_system_rc_3);

                // replace pseudo variables (from TACKY) by addresses on the stack
                // replace illegal MOV (mem2mem) by a combination of mem2reg reg2mem
                asm_ast_fixup_visitor.replace_pseudo = true;
                asm_ast_fixup_visitor.visit_asm_ast_program(
                    &mut tacky_to_intermediate_asm_conversion_visitor.asm_ast_program);

                // output all statements
                asm_ast_fixup_visitor.replace_pseudo = false;
                asm_ast_fixup_visitor.visit_asm_ast_program(
                    &mut tacky_to_intermediate_asm_conversion_visitor.asm_ast_program);

                // DEBUG
                // println!("---------------------------------------------------------------------------------");

                //
                // DEBUG: output intermedate assembler code to file post fixup
                //

                // // DEBUG: print symbol table to console
                // if debug {
                //     symbol_table_rc_3.borrow_mut().print_symbol_table();
                // }

                let mut string_buffer = String::from("");
                let indent = 0usize;

                // print the asm_ast.intasm ast file to disk which contains
                // intermediate assembly for debugging
                print_intermediate_asm_ast_program(
                    &tacky_to_intermediate_asm_conversion_visitor.asm_ast_program,
                    &mut string_buffer,
                    indent);

                // 1. Create or overwrite the file
                // extension intasm == intermediate assembler code
                let file = File::create("build/asm_ast_post_fixup.intasm").expect("Create file failed!");

                // 2. Wrap the file in a BufWriter
                let mut writer = BufWriter::new(file);

                // 3. Write data
                write!(writer, "{}", string_buffer);

                // 4. Explicitly flush the remaining data to disk
                writer.flush().expect("flush failed!");

                //
                // [Step 6] emit assembler instructions
                //

                let emit_gcc = false;
                if emit_gcc {
                    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
                    let mut asm_ast_emitter_visitor = AsmAstGASEmitterVisitor::new();
                    asm_ast_emitter_visitor.visit_data_section(&mut tacky_to_intermediate_asm_conversion_visitor.data_section);
                    asm_ast_emitter_visitor.visit_asm_ast_program(&mut tacky_to_intermediate_asm_conversion_visitor.asm_ast_program);
                    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
                    println!("gcc -c temp.S -o temp.o");
                    println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
                }

                let emit_masm_visual_studio = true;
                // let emit_masm_visual_studio = false;
                if emit_masm_visual_studio {

                    let stack_offset_map = asm_ast_fixup_visitor.stack_offset_map.clone();

                    // TODO: does this make any sense?
                    // How can there be a single stack layout for several functions in the
                    // compilation unit?

                    // DEBUG - output the stack layout
                    if debug {
                        println!("stack_offset_map ----------------------------------------------------------------");
                        let mut index = 0;
                        for (key, value) in stack_offset_map.clone().into_iter() {
                            println!("{}) {} / {:?}", index, key, value);
                            // println!("{} / {:?}", key, value.data_type);
                            index = index + 1;
                        }
                        println!("---------------------------------------------------------------------------------");
                    }

                    // println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
                    let mut asm_ast_emitter_visitor = AsmAstMasmEmitterVisitor::new(type_system_rc_6);
                    asm_ast_emitter_visitor.stack_offset_map = stack_offset_map;
                    asm_ast_emitter_visitor.print_to_console = false;
                    asm_ast_emitter_visitor.visit_imports();
                    asm_ast_emitter_visitor.visit_data_section(&mut tacky_to_intermediate_asm_conversion_visitor.data_section);
                    asm_ast_emitter_visitor.visit_asm_ast_program(&mut tacky_to_intermediate_asm_conversion_visitor.asm_ast_program);

                    // println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
                    // println!("Use MASM from within Visual Studio (Community Edition)");
                    // println!("~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");

                    // 1. Create or overwrite the file
                    // let file = File::create("main.asm").expect("Create file failed!");
                    // let file = File::create("C:\\Users\\U5353\\source\\repos\\test_1\\test_1\\main.asm").expect("Create file failed!");
                    // let file = File::create("C:\\Users\\U5353\\source\\repos\\x64_test\\main.asm").expect("Create file failed!");

                    // use this line for testing with test_driver.bat
                    //let file = File::create(BASE_PATH.to_owned() + "main.asm").expect("Create file failed!");

                    // write into the MSVC solution folder (For test_driver.bat use line above)
                    let file = File::create("C:\\Users\\lapto\\source\\repos\\asm_test\\asm_test\\main.asm").expect("Create file failed!");

                    // 2. Wrap the file in a BufWriter
                    let mut writer = BufWriter::new(file);

                    // 3. Write data
                    write!(writer, "{}", asm_ast_emitter_visitor.string_buffer);

                    // 4. Explicitly flush the remaining data to disk
                    writer.flush().expect("flush failed!");
                }
            }
        }

    } else {

        // DEBUG
        // println!("AST is empty!");
    }

    //
    // Compile main.asm
    //
    // 1. load tooling:
    // "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" x64
    //
    // 2. assemble
    // ml64.exe /c main.asm
    //
    // 3. link
    // link.exe /SUBSYSTEM:console /LARGEADDRESSAWARE:NO main.obj
    //
    // 4. execute
    // ucrt_stdlib_printf_1.exe
    //

    // let output = if cfg!(target_os = "windows") {
    //     Command::new("cmd")
    //         .args(&["/C", "echo hello"])
    //         .output()
    //         // .expect("failed to execute process")
    // } else {
    //     panic!("Operating System not supported yet! :(");
    // };

    // let output = if cfg!(target_os = "windows") {
    //     Command::new("cmd")
    //         .args(&["/C", "C:\"Program Files (x86)\"\\\"Microsoft Visual Studio\"\\2022\\BuildTools\\VC\\Auxiliary\\Build\\vcvarsall.bat x64"])
    //         //.args(&["\"C:\\Program Files (x86)\\Microsoft Visual Studio\\2022\\BuildTools\\VC\\Auxiliary\\Build\\vcvarsall.bat\" x64"])
    //         .output()
    //         // .expect("failed to execute process")
    // } else {
    //     panic!("Operating System not supported yet! :(");
    // };
    // println!("{:?}", output);

    // let output = if cfg!(target_os = "windows") {
    //     Command::new("cmd")
    //         .args(&["/C", "ml64.exe /c main.asm"])
    //         .output()
    //         // .expect("failed to execute process")
    // } else {
    //     panic!("Operating System not supported yet! :(");
    // };
    // println!("{:?}", output);

    // let output = if cfg!(target_os = "windows") {
    //     Command::new("cmd")
    //         .args(&["/C", "echo hello"])
    //         .output()
    //         // .expect("failed to execute process")
    // } else {
    //     panic!("Operating System not supported yet! :(");
    // };

    // let output = if cfg!(target_os = "windows") {
    //     Command::new("cmd")
    //         .args(&["/C", "test_driver.bat"])
    //         .output()
    //         // .expect("failed to execute process")
    // } else {
    //     panic!("Operating System not supported yet! :(");
    // };
    // println!("{:?}", output);

    // println!("end");

    std::process::exit(100);
}
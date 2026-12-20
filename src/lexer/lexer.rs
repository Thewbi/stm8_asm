use std::collections::BTreeMap;
use std::collections::HashMap;
use std::fmt;
use std::fmt::Display;
use std::str::Chars;
use std::vec::IntoIter;

use crate::EpsilonNfa;
use crate::c_ast::ast_node::AstNode;
use crate::example_lexers::c_lexer::IDENTIFIER_TOKEN_ID;
use crate::example_lexers::c_lexer::NEWLINE_TOKEN_ID;
use crate::example_lexers::c_lexer::TABULATOR_TOKEN_ID;
use crate::example_lexers::c_lexer::WHITESPACE_TOKEN_ID;
use crate::parser::parser::LOWER_CASE_TYPES;
use crate::parser::parser::ParserMode;
use crate::parser::parser::ParserTrait;
use crate::regex::enfa::transition_dfa;
use crate::State;
use crate::RegexBuildingBlock;
use crate::Parser;
use crate::DebugNode;
use crate::Rule;
use crate::RuleElement;

use crate::parser::grammar_state::GrammarState;

// This class is a driver rather than real implementation of lexing and parsing.
// Lexing is performed by a DFA. Parsing is performed by the parser struct.
//
// This Lexer contains DFA which accepts all token regular expressions.
// It also contains the parser.
//
// The Lexer feeds input characters to the DFA.
// Should the DFA enter a TrapState (which means a token has been accepted),
// then a token variable is created from the DFA's inner state.
// The created token variable is then forwarded to the parser.
//
// The parser keeps reducing the grammar rules until the start symbol is reduced
// (which means the input applicatio is syntactically sound) or it will refuse input
// by panicing!
//
// The DFA is implemented in regex/enfa.rs as a NFA which is actually a DFA. NFA's can be
// used to represent DFA by just not having more than a single target state for a
// alphabet symbol. You will not find an explicit DFA structure in the code base.
//
// The parser is implemented in parser/parser.rs
//
// The README.md documents the lexer and parser generation and implementation.
//
// About the lifetime 'a.
// The Lexer uses a complex DFA to detect token.
// The DFA is created once and used by several lexers.
// Once created the DFA is never changed and should not be cloned!
// To not copy memory, the dfa is passed around using read-only
// references. This requires the use of lifetime because the rust
// borrow-checker needs to make sure that the lexers are not left
// without a reference to a DFA which has been cleaned up without
// the lexers knowing! The lifetime 'a is the lifetime of the
// DFA and it is also asigned to the lexers. Using this lifetime 'a
// the borrow checker now can make sure that the DFA outlives the
// lexers which reference it!
pub struct Lexer<'a> {
    pub string_data_iterator: IntoIter<char>,
    pub dfa: &'a EpsilonNfa::<State, RegexBuildingBlock>,
    pub current_state_id: usize,
    pub token_string_buffer: String,
    pub lexer_debug: bool,
    pub lexer_token_debug: bool,
    buffered_character_option: Option<char>,
    done: bool,

    pub file: String,
    pub line: usize,
    push_back_option: Option<Token>,
}

impl<'a> Lexer<'a> {

    pub fn new(
        string_data_param: String,
        dfa_param: &'a EpsilonNfa::<State, RegexBuildingBlock>,
        lexer_debug_param: bool,
        lexer_token_debug_param: bool) -> Self
    {
        // // DEBUG
        // println!("{}", string_data_param);
        // if string_data_param.ends_with('\n') {
        //     println!("test");
        // }

        // https://users.rust-lang.org/t/having-an-iterator-as-a-struct-field/86570/2
        // Iterators in rust always have a lifetime parameter and it is hard
        // to store an iterator as a member because the iterator might outlife the
        // memory it iterates over which is unsafe and rust will not allow it.
        // One way to keep an iterator as a member is to also own the data iterated over!
        // Therefor convert the string into a vector of characters and make that
        // vector a part of the struct aka. owned.
        let string_data = string_data_param.chars().collect::<Vec<_>>();
        let lexer = Lexer {
            string_data_iterator: string_data.into_iter(),
            current_state_id: dfa_param.start_state_id,
            dfa: dfa_param,
            token_string_buffer: String::new(),
            lexer_debug: lexer_debug_param,
            lexer_token_debug: lexer_token_debug_param,
            buffered_character_option: None,
            done: false,

            file: String::new(),
            line: 1usize, // line count starts with 1 not 0!
            push_back_option: None,
        };

        // https://stackoverflow.com/questions/28672190/how-do-i-set-the-lifetime-of-a-return-value-as-the-lifetime-of-the-variable-i-mo
        lexer
    }

    pub fn set_push_back(&mut self, push_back_token: Token) {
        self.push_back_option = Some(push_back_token);
    }

    pub fn consume_character(&mut self,
        current_character: char,
        step: &mut usize,
        parser: &mut Parser::<String>,
        rule_map: &BTreeMap<usize, Rule<String>>,
        debug_node_string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        file: &String,
        line: usize,
        node_map: &mut Box<HashMap::<usize, AstNode>>
    ) -> usize {

        // TODO: write line and file into the token before passing it to the parser
        // so that the parser has line and file information

        self.file = file.clone();
        self.line = line;

        // check if there is a valid transition for the next character
        // greedily consume it and do not directly feed a half finished token to the parser

        // // DEBUG
        // if self.lexer_debug {
        //     println!("[LEXER.TRAP_STATE] Lookahead character is: '{}'", lookahead_character);
        // }

        // DEBUG
        if self.lexer_debug {
            println!("[LEXER.consume_character()] Character is: '{}'", current_character);
        }

        let mut next_state_id = self.current_state_id;

        let mut char_consumed = false;
        while !char_consumed {

            // DEBUG
            if self.lexer_debug {
                println!("[LEXER] State: '{}', Input: '{}'",
                    self.current_state_id, current_character);
            }

            //
            // try to transition the large lexer DFA to produce a token for the input.
            //
            // If the input has no valid transition, the DFA transitions into a trap state.
            // This means that the lexer has identified a token.
            //

            next_state_id = transition_dfa(&self.dfa,
                self.current_state_id,
                &RegexBuildingBlock::CharacterLiteral(current_character),
                &self.file,
                self.line);

            // DEBUG
            if self.lexer_debug {
                println!("[LEXER] From State: '{}', To State: '{}'", self.current_state_id, next_state_id);
            }

            // Next, check where the DFA has transitioned to
            //
            //

            if self.dfa.is_trap_state(next_state_id) {

                // DEBUG
                if self.lexer_debug {
                    println!("trap_state_detected: '{}'", next_state_id);
                    println!("[LEXER.TRAP_STATE 2] Emitting '{}', Token-Id: {}, Token-Name: {} | File: {:?}, Line: {:?}",
                        self.token_string_buffer,
                        self.dfa.states[&self.current_state_id].token_id,
                        self.dfa.states[&self.current_state_id].token_name,
                        file,
                        line);
                }

                // create a Token / Terminal
                let token_name = self.dfa.states[&self.current_state_id].token_name.clone();

                //// DEBUG
                //if self.lexer_token_debug {
                //    println!("token_name: '{}'", &token_name);
                //}

                // // ERROR
                // if token_name.len() <= 0 {
                //     println!("trap_state_detected: '{}'", next_state_id);
                //     println!("[LEXER.TRAP_STATE] Emitting '{}', Token-Id: {}, Token-Name: {} | File: {:?}, Line: {:?}",
                //         self.token_string_buffer,
                //         self.dfa.states[&self.current_state_id].token_id,
                //         self.dfa.states[&self.current_state_id].token_name,
                //         file,
                //         line);
                // }

                // in default mode, error on unknown token.
                // Once the lexer has entered inline assembly mode, ignore
                // unknown token errors and just output unknown token.
                // The reason is that unknown token from the view of the C-lexer
                // occur when parsing inline assembly. For example inline assembly has
                // a comment token (;) which the C-lexer does not understand at all
                // and inside comments unknown token are valid. Since the C-lexer
                // does not start inline assembly comments, invalid token reach the
                // C-Lexer
                if parser.parser_mode == ParserMode::Default {
                    // token_name required
                    assert_ne!(token_name, "", "{}",
                        format!("Could not process or identify token! File: '{}', Line: {}", file, line).as_str());
                }

                let terminal = RuleElement::Terminal(token_name);

                // DEBUG
                // this outputs the string and the token generated from the string
                // This is a good starting point for debugging
                if self.lexer_token_debug {
                    println!("[LEXER.TRAP_STATE 1] {:?} ---> {:?} | File: '{:?}', Line: {:?}",
                        self.token_string_buffer,
                        terminal,
                        file,
                        line);
                }

                match self.dfa.states[&self.current_state_id].token_id {

                    NEWLINE_TOKEN_ID |
                    TABULATOR_TOKEN_ID |
                    WHITESPACE_TOKEN_ID => {

                        // if the parser has detected a token which turns on
                        // inline-assembly mode, the parser wants to consume whitespace
                        // characters to detect newlines which separate ASM lines from
                        // each other. So even token of type whitespace (see above)
                        // are passed to the lexer
                        if parser.parser_mode == ParserMode::InlineAssembly {

                            // pass NEWLINE_TOKEN, TAB and WHITESPACE token to the parser
                            parser.provide_input(
                                rule_map,
                                step,
                                &terminal,
                                &self.token_string_buffer,
                                debug_node_string_buffer,
                                debug_node_stack,
                                node_map,
                                file,
                                line
                            );
                        } else {
                            // ignore NEWLINE, TABULATOR and WHITESPACE
                            // - ignoring means, do not forward to the parser

                            // DEBUG
                            if self.lexer_debug {
                                println!("[LEXER.TRAP_STATE 3] NOT Passing token to parser: {:?}, {:?}",
                                    self.token_string_buffer, terminal);
                            }
                        }
                    }

                    // TABULATOR_TOKEN_ID => {
                    //     // ignore NEWLINE, TABULATOR and WHITESPACE
                    //     // - ignoring means, do not forward to the parser

                    //     // DEBUG
                    //     if self.lexer_debug {
                    //         println!("[LEXER.TRAP_STATE] NOT Passing token to parser: {:?}, {:?}", self.token_string_buffer, terminal);
                    //     }
                    // }

                    // NEWLINE_TOKEN_ID => {
                    //     // ignore NEWLINE, TABULATOR and WHITESPACE
                    //     // - ignoring means, do not forward to the parser

                    //     // DEBUG
                    //     if self.lexer_debug {
                    //         println!("[LEXER.TRAP_STATE] NOT Passing token to parser: {:?}, {:?}", self.token_string_buffer, terminal);
                    //     }
                    // }

                    IDENTIFIER_TOKEN_ID => {

                        // DEBUG
                        if self.lexer_debug {
                            println!("[LEXER.TRAP_STATE 4] [IDENTIFIER_TOKEN_ID] [{}:{}] Passing token to parser: {:?}, {:?}", self.file, self.line, self.token_string_buffer, terminal);
                        }

                        // handle typedef
                        //
                        // turn an identifier into a TYPE_NAME,
                        // if the identifier matches a user-defined type

                        let token_is_type: bool;
                        if LOWER_CASE_TYPES {
                            token_is_type = parser.type_system.borrow()
                                .contains_key(&self.token_string_buffer.to_lowercase());
                        } else {
                            token_is_type = parser.type_system.borrow()
                                .contains_key(&self.token_string_buffer);
                        }

                        // DEBUG
                        if self.lexer_debug {
                            if token_is_type {
                                println!("[LEXER][LEXER_TYPE_RESOLUTION] [{}:{}]: '{}' is a type!", self.file, self.line, self.token_string_buffer);
                            } else {
                                println!("[LEXER][LEXER_TYPE_RESOLUTION] [{}:{}]: '{}' is NOT a type!", self.file, self.line, self.token_string_buffer);
                            }
                        }

                        if token_is_type {

                            // DEBUG
                            if self.lexer_debug {
                                println!("[Lexer::consume_character()] {}", self.token_string_buffer);
                            }

                            // pass "TYPE_NAME" token to the parser instead of an "IDENTIFIER" token
                            parser.provide_input(
                                rule_map,
                                step,
                                &RuleElement::Terminal(String::from("TYPE_NAME")),
                                &self.token_string_buffer,
                                debug_node_string_buffer,
                                debug_node_stack,
                                node_map,
                                file,
                                line
                            );

                        } else {

                            // pass token to the parser
                            parser.provide_input(
                                rule_map,
                                step,
                                &terminal,
                                &self.token_string_buffer,
                                debug_node_string_buffer,
                                debug_node_stack,
                                node_map,
                                file,
                                line
                            );

                        }
                    }

                    _ => {

                        // DEBUG
                        if self.lexer_debug {
                            println!("[LEXER.TRAP_STATE 5] [_] [{}:{}] Passing token to parser: {:?}, {:?}", self.file, self.line, self.token_string_buffer, terminal);
                        }

                        if rule_map.len() > 0 {
                            // pass token to the parser
                            parser.provide_input(
                                rule_map,
                                step,
                                &terminal, // this is the token produced by the lexer
                                &self.token_string_buffer,
                                debug_node_string_buffer,
                                debug_node_stack,
                                node_map,
                                file,
                                line
                            );
                        } else {
                            println!("[WARN] No rules supplied! Not calling parser!");
                            *step = *step + 1;
                        }
                    }
                }

                // reset the lexer's DFA back to the start state and
                // try to accept the symbol again which was read from input already
                char_consumed = false;
                self.current_state_id = self.dfa.start_state_id;
                self.token_string_buffer.clear();

            } else if self.dfa.is_end_state(next_state_id) {

                // if the state is normal or an end state, just consume the character
                //
                //

                self.token_string_buffer.push(current_character);

                char_consumed = true;

                // DEBUG
                if self.lexer_debug {
                    println!("[LEXER] Consumed '{}', Token-Id: {}, Token-Name: {} | File: {:?}, Line: {:?}",
                        self.token_string_buffer,
                        self.dfa.states[&next_state_id].token_id,
                        self.dfa.states[&next_state_id].token_name,
                        file,
                        line
                    );
                }

            } else {

                //
                // if the state is normal or an end state, just consume the character
                //

                // DEBUG
                // println!("STATE '{}' NOT END STATE!", current_state_id);

                self.token_string_buffer.push(current_character);

                char_consumed = true;

                // DEBUG
                if self.lexer_debug {
                    println!("[LEXER] Consumed '{}', Token-Id: {}, Token-Name: {} | File: {:?}, Line: {:?}",
                        self.token_string_buffer,
                        self.dfa.states[&next_state_id].token_id,
                        self.dfa.states[&next_state_id].token_name,
                        file,
                        line
                    );
                }
            }
        }

        self.current_state_id = next_state_id;

        next_state_id
    }

    pub fn parser_provide_input(&mut self,
        parser: &mut Parser::<String>,
        step: &mut usize,
        rule_map: &BTreeMap<usize, Rule<String>>,
        rule_element: &RuleElement<String>,
        debug_node_string_buffer: &mut String,
        debug_node_stack: &mut Vec::<DebugNode>,
        node_map: &mut Box<HashMap::<usize, AstNode>>,
        file: &String,
        line: usize
    ) {
        // pass token to the parser
        parser.provide_input(
            &rule_map,
            step,
            rule_element,
            &self.token_string_buffer,
            debug_node_string_buffer,
            debug_node_stack,
            node_map,
            file,
            line
        );
    }
}

#[derive(Clone, PartialEq)]
pub struct Token {
    pub token_id: usize,
    pub text: String,
    pub terminal: RuleElement<String>,
    pub file: String,
    pub line: usize,
    pub weight: usize,
}

impl Token {

    pub fn new() -> Token {
        Token {
            token_id: 0,
            text: String::new(),
            terminal: RuleElement::Unknown,
            file: String::new(),
            line: 0usize,
            weight: 0,
        }
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Token").field("token_id", &self.token_id).field("text", &self.text).field("terminal", &self.terminal).finish()
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {

        // write!(f, "{{\n").expect("Write failed!");
        // write!(f, "  TokenId: '{}',\n", self.token_id).expect("Write failed!");
        // write!(f, "  Text: '{}',\n", self.text).expect("Write failed!");
        // write!(f, "  Type: {:?}\n", self.terminal).expect("Write failed!");
        // write!(f, "}}").expect("Write failed!");

        write!(f, "{}", self.text).expect("Write failed!");

        Ok(())
    }
}

impl Iterator for Lexer<'_> {

    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {

        if let Some(push_back) = &self.push_back_option.clone() {
            self.push_back_option = None;
            return Some(push_back.clone());
        }

        while !self.done {

            let current_character;

            // if a character is buffered, use that character instead
            // of pulling in the next character from the file
            match self.buffered_character_option {

                Some(buffered_character) => {
                    // // DEBUG
                    // println!("buffered_character: {:?}", buffered_character);
                    // if buffered_character == '\n' {
                    //     println!("newline");
                    // }

                    current_character = buffered_character;
                    self.buffered_character_option = None;
                }

                _ => {
                    // pull in the next character from the file
                    let current_character_option = self.string_data_iterator.next();
                    match current_character_option {
                        Some(current_character_value) => {
                            // DEBUG
                            if self.lexer_debug {
                                println!("current_character_value: {:?}", current_character_value);
                                if current_character_value == '\n' {
                                    println!("newline");
                                }
                            }

                            current_character = current_character_value;
                        }
                        _ => {
                            // push out the remaining data if the buffer has data left
                            if self.token_string_buffer.len() > 0 {
                                // add a dummy character which will terminate the last token
                                current_character = '\n';
                                self.done = true;
                            } else {
                                self.done = true;
                                continue;
                            }
                        }
                    }
                }
            }

            // // DEBUG
            // println!("current_character: {:?}", current_character);
            // if current_character == '\n' {
            //     println!("newline");
            // }

            // for debugging, increase line number
            if current_character == '\n' {
                self.line = self.line + 1;
            }

            let mut next_state_id = self.current_state_id;

            let mut char_consumed = false;
            while !char_consumed {

                // // DEBUG
                // if self.lexer_debug {
                //     println!("[LEXER] State; '{}', Input: '{}', lookahead: '{}'",
                //         self.current_state_id, current_character, lookahead_character);
                // }

                //
                // try to transition the large lexer DFA to produce a token for the input.
                //
                // If the input has no valid transition, the DFA transitions into a trap state.
                // This means that the lexer has identified a token.
                //

                next_state_id = transition_dfa(&mut self.dfa,
                    self.current_state_id,
                    &RegexBuildingBlock::CharacterLiteral(current_character),
                    &self.file,
                    self.line);

                // DEBUG
                if self.lexer_debug {
                    println!("[LEXER] From State: '{}', To State: '{}'", self.current_state_id, next_state_id);
                }

                //
                // Next, check where the DFA has transitioned to
                //

                if self.dfa.is_trap_state(next_state_id) {

                    // DEBUG
                    if self.lexer_debug {
                        println!("[LEXER.TRAP_STATE 6] Emitting '{}', Token-Id: {},
                            Token-Name: {} | File: {:?}, Line: {:?}",
                            self.token_string_buffer,
                            self.dfa.states[&self.current_state_id].token_id,
                            self.dfa.states[&self.current_state_id].token_name,
                            self.file,
                            self.line
                        );
                        println!("");
                    }

                    // create a Token / Terminal
                    let terminal = RuleElement::Terminal(
                        self.dfa.states[&self.current_state_id].token_name.clone());

                    // DEBUG - this outputs the string and the token generated from the string
                    // This is a good starting point for debugging
                    if self.lexer_token_debug {
                        println!("[LEXER.TRAP_STATE 7] {:?} ---> {:?} | File: {:?}, Line: {:?}",
                            self.token_string_buffer,
                            terminal,
                            self.file,
                            self.line
                        );
                    }

                    self.buffered_character_option = Some(current_character);

                    // make sure there is a valid reference to a file (convenient debugging)
                    if self.file.is_empty() {
                        panic!();
                    }

                    let dfa_state = &self.dfa.states[&self.current_state_id];
                    let token_id = dfa_state.token_id;

                    // create token
                    let token = Token {
                        token_id: token_id,
                        text: self.token_string_buffer.clone(),
                        terminal: terminal.clone(),
                        file: self.file.clone(),
                        line: self.line,
                        weight: 0usize,
                    };

                    char_consumed = false;

                    // reset the lexer's DFA back to the start state and
                    // try to accept the symbol again which was read from input already
                    self.current_state_id = self.dfa.start_state_id;
                    self.token_string_buffer.clear();

                    // return token
                    return Some(token);

                } else if self.dfa.is_end_state(next_state_id) {

                    //
                    // if the state is normal or an end state, just consume the character
                    //

                    self.token_string_buffer.push(current_character);

                    char_consumed = true;

                    // DEBUG
                    if self.lexer_debug {
                        println!("[LEXER] Consumed '{}', Token-Id: {}, Token-Name: {}",
                            // | File: {:?}, Line: {:?}",
                            self.token_string_buffer,
                            self.dfa.states[&next_state_id].token_id,
                            self.dfa.states[&next_state_id].token_name,
                            // file,
                            // line
                        );
                    }

                } else {

                    //
                    // if the state is normal or an end state, just consume the character
                    //

                    // DEBUG
                    // println!("STATE '{}' NOT END STATE!", current_state_id);

                    self.token_string_buffer.push(current_character);

                    char_consumed = true;

                    // DEBUG
                    if self.lexer_debug {
                        println!("[LEXER] Consumed '{}', Token-Id: {}, Token-Name: {}",
                            // | File: {:?}, Line: {:?}",
                            self.token_string_buffer,
                            self.dfa.states[&next_state_id].token_id,
                            self.dfa.states[&next_state_id].token_name,
                            // file,
                            // line
                        );
                    }
                }
            }

            self.current_state_id = next_state_id;
        }
        return None;
    }
}

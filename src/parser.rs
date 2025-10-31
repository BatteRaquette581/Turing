use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;
use std::path::PathBuf;
use std::rc::Rc;

use crate::ast;
use crate::lexer::lexer;
use crate::token;
use crate::token::TokenTrait as _;

fn rpn_to_ast(file: PathBuf, output_queue: &mut VecDeque<Rc<dyn token::TokenTrait>>) -> Rc<dyn ast::ASTNodeTrait> {
    let mut value_stack: Vec<Rc<dyn ast::ASTNodeTrait>> = vec![];

    while output_queue.len() > 0 {
        let token: Rc<dyn token::TokenTrait> = output_queue.pop_front().expect("failed to fetch token").clone();
        let _token_name: String = token.get_name();
        let token_name: &str = _token_name.as_str();

        if ast::OPERATOR_ENUM_MAP.contains_key(token_name) {
            let rhs: Rc<dyn ast::ASTNodeTrait> = value_stack
                .pop()
                .expect(format!("[{}:{} {}] an operation needs to have at least 1 value at the right of the operator", token.get_line(), token.get_column(), file.display()).as_str());
            let mut lhs: Option<Rc<dyn ast::ASTNodeTrait>> = None;
            if token_name != "ADDRESS_OF" {
                lhs = Some(value_stack
                    .pop()
                    .expect(format!("[{}:{} {}] an operation needs to have 2 values at the left and the right of the operator (except for #)", token.get_line(), token.get_column(), file.display()).as_str()));
            }
            value_stack.push(Rc::new(ast::BinaryOperationNode {
                line: token.get_line(),
                column: token.get_column(),
                lhs,
                rhs,
                operation: ast::OPERATOR_ENUM_MAP
                    .get(token_name)
                    .expect("unknown operation in operator enum map")
                    .clone(),
            }));
        } else if token_name == "IDENTIFIER" {
            let identifier_token: &token::IdentifierToken = token
                .as_any()
                .downcast_ref::<token::IdentifierToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken");
            value_stack.push(Rc::new(ast::IdentifierNode {
                line: identifier_token.get_line(),
                column: identifier_token.get_column(),
                identifier: identifier_token.identifier.clone(),
            }));
        } else if token_name == "INTEGER_LITERAL" {
            let integer_literal_token: &token::IntegerLiteralToken = token
                .as_any()
                .downcast_ref::<token::IntegerLiteralToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &IntegerLiteralToken");
            value_stack.push(Rc::new(ast::IntegerLiteralNode {
                line: integer_literal_token.get_line(),
                column: integer_literal_token.get_column(),
                number: integer_literal_token.number,
            }));
        } else {
            panic!("[{}:{} {}] unsupported binary operation token, debug: {}", token.get_line(), token.get_column(), file.display(), token.debug())
        }
    }

    value_stack.first().expect("failed to fetch value from value stack").clone()
}

fn parse_binary_expression(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, stop_at_closed_parentheses: bool) -> Rc<dyn ast::ASTNodeTrait> {
    // uses the shunting yard algorithm
    let mut output_queue: VecDeque<Rc<dyn token::TokenTrait>> = VecDeque::new();
    let mut operator_stack: Vec<Rc<dyn token::TokenTrait>> = vec![];

    while *i < tokens.len() {
        let token: Rc<dyn token::TokenTrait> = tokens.get(*i).expect("failed to fetch token").clone();
        let _token_name: String = token.get_name();
        let token_name: &str = _token_name.as_str();

        if vec!["INTEGER_LITERAL", "IDENTIFIER"].contains(&token_name) {
            output_queue.push_back(token);
        } else if token_name == "PARENTHESES_OPEN" {
            operator_stack.push(token);
        } else if token_name == "PARENTHESES_CLOSED" {
            if stop_at_closed_parentheses {
                break;
            }
            let mut found_parentheses: bool = false;
            while operator_stack.len() > 0 {
                let operator: &Rc<dyn token::TokenTrait> = operator_stack
                    .last()
                    .expect("failed to fetch operator from operator stack");
                let _operator_name: String = operator.get_name();
                let operator_name: &str = _operator_name.as_str();
                if operator_name == "PARENTHESES_OPEN" {
                    operator_stack.pop().expect("failed to pop operator from operator stack");
                    found_parentheses = true;
                    break;
                } else {
                    output_queue.push_back(operator_stack.pop().expect("failed to pop operator from operator stack"));
                }
            }
            if !found_parentheses {
                panic!("[{}:{} {}] mismatched parentheses", token.get_line(), token.get_column(), file.display())
            }
        } else if ast::OPERATOR_PRECEDENCE.contains_key(token_name) {
            while operator_stack.len() > 0 {
                let operator: &Rc<dyn token::TokenTrait> = operator_stack
                    .last()
                    .expect("failed to fetch operator from operator stack");
                let _operator_name: String = operator.get_name();
                let operator_name: &str = _operator_name.as_str();
                if operator_name == "PARENTHESES_OPEN" {
                    break;
                }
                if ast::OPERATOR_PRECEDENCE
                    .get(operator_name)
                    .expect(format!("lhs operator {} not listed in operator precedence hashmap", operator_name).as_str())
                <   ast::OPERATOR_PRECEDENCE
                    .get(token_name)
                    .expect(format!("rhs operator {} not listed in operator precedence hashmap", operator_name).as_str()) {
                    break;
                }
                output_queue.push_back(operator_stack.pop().expect("failed to pop operator from operator stack"));
            }
            operator_stack.push(token);
        } else if token_name == "KEYWORD" { 
            let keyword: String = token
                .as_any()
                .downcast_ref::<token::KeywordToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &KeywordToken")
                .keyword
                .clone();
            if keyword == "true" {
                output_queue.push_back(Rc::new(token::IntegerLiteralToken {line: token.get_line(), column: token.get_column(), number: 1}));
            } else if keyword == "false" {
                output_queue.push_back(Rc::new(token::IntegerLiteralToken {line: token.get_line(), column: token.get_column(), number: 0}));
            } else {
                panic!("[{}:{} {}] unexpected keyword in binary expression {}", token.get_line(), token.get_column(), file.display(), token.debug())
            }
        } else if token_name == "SEMICOLON" || token_name == "BRACES_OPEN" || token_name == "COMMA" {
            // hack: stop parsing since this necessarily marks the end of a binary expression
            break;
        } else {
            panic!("[{}:{} {}] unexpected binary expression token {}", token.get_line(), token.get_column(), file.display(), token.debug())
        }

        *i += 1;
    } 

    while operator_stack.len() > 0 {
        output_queue.push_back(operator_stack.pop().expect("failed to pop operator off operator stack"));
    }

    rpn_to_ast(file, &mut output_queue)
}

macro_rules! expect_token {
    ($file: expr, $tokens:ident, $i:ident, $expected:literal, $action:literal, $increment:literal) => {
        {
            if *$i == $tokens.len() { panic!("[{}] expected {} instead of EOF to {}", $file.display(), $expected, $action) }
            let token: Rc<dyn token::TokenTrait> = $tokens
                .get(*$i)
                .expect("failed to fetch token")
                .clone();
            if token.get_name() != $expected {
                panic!("[{}:{} {}] expected {} instead of {} after datatype to {}",
                token.get_line(), token.get_column(), $file.display(), $expected, token.get_name(), $action)
            }

            if $increment {
                *$i += 1;
            }
            token
        }
    };
}

fn parse_declaration(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::DeclarationNode> {
    let datatype_token: Rc<dyn token::TokenTrait> = tokens
        .get(*i)
        .expect("failed to fetch token")
        .clone();
    let datatype: token::DatatypeEnum = datatype_token
        .as_any()
        .downcast_ref::<token::DatatypeToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &DatatypeToken")
        .datatype
        .clone();
    *i += 1;
    if *i == tokens.len() { panic!("[{}] expected identifier instead of EOF to declare a variable", file.display()) }

    let identifier_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "IDENTIFIER", "declare a variable", true);
    let identifier: String = identifier_token
        .as_any()
        .downcast_ref::<token::IdentifierToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
        .identifier
        .clone();

    expect_token!(file.clone(), tokens, i, "EQUAL_SIGN", "declare a variable", true);

    let value: Rc<dyn ast::ASTNodeTrait> = parse_binary_expression(file.clone(), tokens, i, false);

    expect_token!(file.clone(), tokens, i, "SEMICOLON", "declare a variable", false);

    Rc::new(ast::DeclarationNode {line: datatype_token.get_line(), column: datatype_token.get_column(), datatype, identifier, value})
}

fn parse_definition(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::DefinitionNode> {
    let identifier_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "IDENTIFIER", "define a variable", true);
    let identifier: String = identifier_token
        .as_any()
        .downcast_ref::<token::IdentifierToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
        .identifier
        .clone();
    
    expect_token!(file.clone(), tokens, i, "EQUAL_SIGN", "define a variable", true);

    let value: Rc<dyn ast::ASTNodeTrait> = parse_binary_expression(file.clone(), tokens, i, false);
    
    expect_token!(file.clone(), tokens, i, "SEMICOLON", "define a variable", false);

    Rc::new(ast::DefinitionNode {line: identifier_token.get_line(), column: identifier_token.get_column(), identifier, value})
}

fn parse_conditional_statement(file: PathBuf, imported_files: &mut HashSet<PathBuf>, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, function: bool) -> Rc<ast::ConditionalStatementNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;
    if *i == tokens.len() { panic!("[{}] expected condition after if keyword instead of EOF to make a conditional statement", file.display()) }

    let condition: Rc<dyn ast::ASTNodeTrait> = parse_binary_expression(file.clone(), tokens, i, false);

    expect_token!(file.clone(), tokens, i, "BRACES_OPEN", "make a conditional statement", true);

    let if_block: Rc<ast::BlockNode> = parse_block(file.clone(), imported_files, tokens, i, false, function);

    expect_token!(file.clone(), tokens, i, "BRACES_CLOSED", "make a conditional statement", false);

    if *i + 1 == tokens.len() {
        return Rc::new(ast::ConditionalStatementNode {line, column, condition, if_block, else_block: None});
    }
    *i += 1;

    let else_token: Rc<dyn token::TokenTrait> = tokens.get(*i).expect("failed to fetch token").clone();
    if else_token.get_name() != "KEYWORD" {
        *i -= 1;
        return Rc::new(ast::ConditionalStatementNode {line, column, condition, if_block, else_block: None});
    }
    let else_keyword: String = else_token
        .as_any()
        .downcast_ref::<token::KeywordToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &KeywordToken")
        .keyword
        .clone();
    if else_keyword != "else" {
        *i -= 1;
        return Rc::new(ast::ConditionalStatementNode {line, column, condition, if_block, else_block: None});
    }
    *i += 1;

    expect_token!(file.clone(), tokens, i, "BRACES_OPEN", "make a conditional statement", true);

    let else_block: Rc<ast::BlockNode> = parse_block(file.clone(), imported_files, tokens, i, false, function);
    
    expect_token!(file.clone(), tokens, i, "BRACES_CLOSED", "make a conditional statement", false);

    Rc::new(ast::ConditionalStatementNode {line, column, condition, if_block, else_block: Some(else_block)})
}

fn parse_unbounded_loop(file: PathBuf, imported_files: &mut HashSet<PathBuf>, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, function: bool) -> Rc<ast::UnboundedLoopNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;
    if *i == tokens.len() { panic!("[{}] expected condition after while keyword instead of EOF to make an unbounded loop", file.display()) }

    let condition: Rc<dyn ast::ASTNodeTrait> = parse_binary_expression(file.clone(), tokens, i, false);
    
    expect_token!(file.clone(), tokens, i, "BRACES_OPEN", "make an unbounded loop", true);

    let block: Rc<ast::BlockNode> = parse_block(file.clone(), imported_files, tokens, i, false, function);

    expect_token!(file.clone(), tokens, i, "BRACES_CLOSED", "make an unbounded loop", false);

    Rc::new(ast::UnboundedLoopNode {line, column, condition, block})
}

fn parse_asm_block(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::ASMNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;
    if *i == tokens.len() { panic!("[{}] expected asm string after asm keyword instead of EOF to make an asm statement", file.display()) }

    let asm_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "STRING", "make an asm statement", true);
    let asm: String = asm_token
        .as_any()
        .downcast_ref::<token::StringToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
        .value
        .clone();

    expect_token!(file.clone(), tokens, i, "SEMICOLON", "make an asm statement", false);
    Rc::new(ast::ASMNode {line, column, asm})
}

fn parse_function_declaration(file: PathBuf, imported_files: &mut HashSet<PathBuf>, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::FunctionNode> {
    
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;
    if *i == tokens.len() { panic!("expected function return datatype after while keyword instead of EOF to declare a function") }
    
    let function_name_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "IDENTIFIER", "declare a function", true);
    let function_name: String = function_name_token
        .as_any()
        .downcast_ref::<token::IdentifierToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
        .identifier
        .clone();

    expect_token!(file.clone(), tokens, i, "PARENTHESES_OPEN", "declare a function", true);

    let mut parameters: Vec<Rc<ast::FunctionParameterNode>> = vec![];
    let mut is_first_parameter: bool = true;
    let mut parsing_parameters: bool = true;
    while parsing_parameters {
        let token: Rc<dyn token::TokenTrait> = tokens
            .get(*i)
            .expect("failed to fetch token")
            .clone();

        if token.get_name() == "PARENTHESES_CLOSED" {
            parsing_parameters = false;
            *i += 1;
        } else if token.get_name() == "DATATYPE" || token.get_name() == "COMMA" || token.get_name() == "BITWISE_AND" {
            if !is_first_parameter {
                expect_token!(file.clone(), tokens, i, "COMMA", "declare a function", true);
            } else {
                is_first_parameter = false;
            }

            let datatype_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "DATATYPE", "declare a function", true);
            let datatype: token::DatatypeEnum = datatype_token
                .as_any()
                .downcast_ref::<token::DatatypeToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &DatatypeToken")
                .datatype
                .clone();

            let identifier_token: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "IDENTIFIER", "declare a function", true);
            let identifier: String = identifier_token
                .as_any()
                .downcast_ref::<token::IdentifierToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
                .identifier
                .clone();

            parameters.push(Rc::new(ast::FunctionParameterNode {
                line: datatype_token.get_line(),
                column: datatype_token.get_column(),
                identifier,
                datatype
            }));
        } else {
            panic!("[{}:{} {}] unknown {} token in function declaration", token.get_line(), token.get_column(), file.display(), token.get_name())
        }

        if *i == tokens.len() {
            if parsing_parameters {
                panic!("expected function parameter after function name instead of EOF to declare a function")
            } else {
                panic!("expected function body after function parameters instead of EOF to declare a function")
            }
        }
    }

    *i += 1;
    let block: Rc<ast::BlockNode> = parse_block(file, imported_files, tokens, i, false, true);

    Rc::new(ast::FunctionNode {line, column, identifier: function_name, parameters, block})
}

fn parse_return_statement(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, function: bool) -> Rc<ast::ReturnNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    if !function {
        panic!("[{}:{} {}] a return statement must be in a function", line, column, file.display())
    }
    *i += 1;

    Rc::new(ast::ReturnNode {line, column})
}

fn parse_call_statement(file: PathBuf, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::CallNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;

    let function_token:  Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "IDENTIFIER", "call a procedure", true);
    let function: String = function_token
        .as_any()
        .downcast_ref::<token::IdentifierToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &IdentifierToken")
        .identifier
        .clone();

    expect_token!(file.clone(), tokens, i, "PARENTHESES_OPEN", "call a procedure", true);

    let mut arguments: Vec<Rc<dyn ast::ASTNodeTrait>> = vec![];
    let mut is_first_argument: bool = true;
    loop {
        let token_name: String = tokens
            .get(*i)
            .expect("failed to fetch token")
            .get_name();
        if token_name == "PARENTHESES_CLOSED" {
            break;
        }

        if !is_first_argument {
            expect_token!(file.clone(), tokens, i, "COMMA", "call a function", true);
        }

        arguments.push(parse_binary_expression(file.clone(), tokens, i, true));
        is_first_argument = false;

        if *i == tokens.len() {
            panic!("expected function arguments after function name instead of EOF to call a function")
        }
    }

    *i += 1;
    expect_token!(file.clone(), tokens, i, "SEMICOLON", "call a function", false);

    Rc::new(ast::CallNode {line, column, function, arguments})
}

fn parse_include_statement(file: PathBuf, imported_files: &mut HashSet<PathBuf>, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize) -> Rc<ast::ProgramNode> {
    let line: usize = tokens[*i].get_line();
    let column: usize = tokens[*i].get_column();
    *i += 1;

    let path: Rc<dyn token::TokenTrait> = expect_token!(file.clone(), tokens, i, "STRING", "include a .turing file", true);
    let mut pathbuf: PathBuf = PathBuf::new();
    pathbuf.push(path
        .as_any()
        .downcast_ref::<token::StringToken>()
        .expect("failed to downcast Rc<dyn token::TokenTrait> to &StringNode")
        .value
        .clone());
    pathbuf.set_extension("turing");

    if imported_files.contains(&pathbuf) {
        return Rc::new(ast::ProgramNode {
            line: 0,
            column: 0,
            file: PathBuf::new(),
            imported_files: HashSet::new(),
            statements: vec![]
        });
    }
    if !pathbuf.exists() {
        panic!("[{}:{} {}] .turing file include path {} doesn't exist", line, column, file.display(), pathbuf.display())
    }
    if !pathbuf.is_file() {
        panic!("[{}:{} {}] .turing file include path {} is not a file", line, column, file.display(), pathbuf.display())
    }

    let contents: String = read_to_string(&pathbuf)
        .expect(format!("[{}:{} {}] failed to read file {}", line, column, file.display(), pathbuf.display()).as_str());
    imported_files.insert(pathbuf.clone());
    let program: Rc<ast::ProgramNode> = parser(&lexer(&contents, pathbuf.clone()), pathbuf, imported_files.clone());
    imported_files.extend(program.imported_files.clone());
    program
}

fn parse_block(file: PathBuf, imported_files: &mut HashSet<PathBuf>, tokens: &Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, root: bool, function: bool) -> Rc<ast::BlockNode> {
    let mut statements: Vec<Rc<dyn ast::ASTNodeTrait>> = vec![];
    let mut broke_out: bool = false;
    let mut is_in_a_comment: bool = false;
    let mut comment_line: usize = 0;
    let mut comment_column: usize = 0;

    while *i < tokens.len() {
        let token: Rc<dyn token::TokenTrait> = tokens.get(*i).expect("failed to fetch token").clone();
        let _token_name: String = token.get_name();
        let token_name: &str = _token_name.as_str();

        if is_in_a_comment {
            *i += 1;
            if token_name == "COMMENT_END" {
                is_in_a_comment = false;
            }
            continue;
        } else if token_name == "COMMENT_START" {
            is_in_a_comment = true;
            comment_line = token.get_line();
            comment_column = token.get_column();
            *i += 1;
            continue;
        } else if token_name == "BRACES_CLOSED" {
            if root {
                panic!("[{}:{} {}] non-matching closed brace", token.get_line(), token.get_column(), file.display())
            }
            broke_out = true;
            break;
        } else if token_name == "BRACES_OPEN" {
            *i += 1;
            statements.push(parse_block(file.clone(), imported_files, tokens, i, false, function))
        } else if token_name == "DATATYPE" {
            statements.push(parse_declaration(file.clone(), tokens, i));
        } else if token_name == "IDENTIFIER" {
            statements.push(parse_definition(file.clone(), tokens, i));
        } else if token_name == "KEYWORD" {
            let keyword: String = token
                .as_any()
                .downcast_ref::<token::KeywordToken>()
                .expect("failed to downcast Rc<dyn token::TokenTrait> to &KeywordToken")
                .keyword
                .clone();
            match keyword.as_str() {
                "if" => { statements.push(parse_conditional_statement(file.clone(), imported_files, tokens, i, function)); },
                "while" => { statements.push(parse_unbounded_loop(file.clone(), imported_files, tokens, i, function)); },
                "asm" => { statements.push(parse_asm_block(file.clone(), tokens, i)); },
                "proc" => { statements.push(parse_function_declaration(file.clone(), imported_files, tokens, i)); },
                "return" => { statements.push(parse_return_statement(file.clone(), tokens, i, function)); },
                "call" => { statements.push(parse_call_statement(file.clone(), tokens, i)); },
                "include" => { statements.push(parse_include_statement(file.clone(), imported_files, tokens, i)); },
                _ => panic!("[{}:{} {}] unexpected keyword {}", token.get_line(), token.get_column(), keyword, file.display())
            }
        } else {
            panic!("[{}:{} {}] unexpected token {}", token.get_line(), token.get_column(), token_name, file.display())
        }

        *i += 1;
    }

    if is_in_a_comment {
        panic!("[{}:{} {}] unclosed comment", comment_line, comment_column, file.display())
    }
    if !root && !broke_out {
        panic!("expected closing braces instead of EOF")
    }

    Rc::new(ast::BlockNode {
        line: if root {0} else {tokens[*i - if !broke_out {1} else {0}].get_line()},
        column: if root {0} else {tokens[*i - if !broke_out {1} else {0}].get_column()},
        statements
    })
}

pub fn parser(tokens: &Vec<Rc<dyn token::TokenTrait>>, file: PathBuf, imported_files: HashSet<PathBuf>) -> Rc<ast::ProgramNode> {
    Rc::new(ast::ProgramNode {
        line: 0,
        column: 0,
        file: file.clone(),
        imported_files: imported_files.clone(),
        statements: parse_block(file.clone(), &mut imported_files.clone(), tokens, &mut 0, true, false).statements.clone()
    })
}

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::ast;
use crate::ast::ASTNodeTrait as _;

#[derive(Clone)]
enum OperationSideEnum {
    Left,
    Right,
    Root
}

fn get_operation_side_register(side: OperationSideEnum) -> char {
    return match side {
        OperationSideEnum::Left => 'B',
        OperationSideEnum::Right => 'C',
        OperationSideEnum::Root => 'D',
    };
}

#[allow(unreachable_patterns)]
fn codegen_binary_operation(file: PathBuf, node: Rc<dyn ast::ASTNodeTrait>, lines: &mut Vec<String>, variables: &mut HashMap<String, String>, directives: &mut Vec<String>, side: OperationSideEnum, label_i: &mut usize, functions: &mut HashMap<String, ast::FunctionNode>) {
    let token_name: String = node.get_name();
    let destination: char = get_operation_side_register(side);

    match token_name.as_str() {
        "INTEGER_LITERAL" => {
            let number: u16 = node
                .as_any()
                .downcast_ref::<ast::IntegerLiteralNode>()
                .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &IntegerLiteralNode")
                .number;
            lines.push(format!("mov {},{}", number, destination));
        },

        "IDENTIFIER" => {
            let identifier: String = node
                .as_any()
                .downcast_ref::<ast::IdentifierNode>()
                .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &IdentifierNode")
                .identifier
                .clone();
            let address: String = variables
                .get(&identifier)
                .expect(format!("[{}:{} {}] unknown variable {}, perhaps out of scope or undeclared?",
                node.get_line(), node.get_column(), file.display(), identifier).as_str())
                .clone();
            if address.chars().last().unwrap() != '!' {
                lines.push(format!("load {},{}", address, destination));
            } else {
                let mut modified_address: String = address.clone();
                modified_address.pop();
                modified_address.push(destination);
                lines.push(modified_address);
                lines.push(format!("load {0},{0}", destination));
            }
        },

        "BINARY_OPERATION" => {
            let binary_operation_node: ast::BinaryOperationNode = node
                .as_any()
                .downcast_ref::<ast::BinaryOperationNode>()
                .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &BinaryOperationNode")
                .clone();
            let binary_operation_node_clone: ast::BinaryOperationNode = binary_operation_node.clone();
            let rhs_name: String = binary_operation_node_clone.rhs.get_name();
            if rhs_name == "BINARY_OPERATION" {
                codegen_binary_operation(file.clone(), binary_operation_node_clone.rhs, lines, variables, directives, OperationSideEnum::Right, label_i, functions);
                if binary_operation_node_clone.lhs.is_some() {
                    codegen_binary_operation(file.clone(), binary_operation_node_clone.lhs.unwrap(), lines, variables, directives, OperationSideEnum::Left, label_i, functions);
                }
            } else {
                if binary_operation_node_clone.lhs.is_some() {
                    codegen_binary_operation(file.clone(), binary_operation_node_clone.lhs.unwrap(), lines, variables, directives, OperationSideEnum::Left, label_i, functions);
                }
                if binary_operation_node.operation != ast::BinaryOperationEnum::AddressOf {
                    codegen_binary_operation(file.clone(), binary_operation_node_clone.rhs, lines, variables, directives, OperationSideEnum::Right, label_i, functions);
                }
            }
            let mut is_source_d: bool = false;
            let operation_name: &str;
            let mut is_logical_operation: bool = false;

            match binary_operation_node.operation {
                ast::BinaryOperationEnum::Addition => operation_name = "add",
                ast::BinaryOperationEnum::Subtraction => operation_name = "sub",
                ast::BinaryOperationEnum::Multiplication => { operation_name = "mul"; is_source_d = true; },
                ast::BinaryOperationEnum::FloorDivision => {
                    if rhs_name != "INTEGER_LITERAL" {
                        panic!("[{}:{} {}] failed to compute a floor division operation: the right operand in a floor division operation can only be an integer literal",
                        node.get_line(), node.get_column(), file.display());
                    }
                    let rhs: u16 = binary_operation_node
                        .rhs
                        .as_any()
                        .downcast_ref::<ast::IntegerLiteralNode>()
                        .unwrap()
                        .number;
                    if rhs == 0 {
                        panic!("[{}:{} {}] failed to compute a floor division operation: the right operand cannot be 0, division by 0 is illegal",
                        node.get_line(), node.get_column(), file.display());
                    }
                    
                    // it's fine to keep it u32 since we know it's a 16-bit value due to the modulo
                    let b: u32 = (65536f32 / (rhs as f32) % 65536f32).round() as u32;

                    lines.push(format!("mul B,{}", b));
                    if destination != 'C' {
                        lines.push(format!("mov C,{}", destination));
                    }
                    return;
                },
                ast::BinaryOperationEnum::BitShiftLeft => operation_name = "shl",
                ast::BinaryOperationEnum::BitShiftRight => operation_name = "shr",
                ast::BinaryOperationEnum::BitwiseAND => operation_name = "and",
                ast::BinaryOperationEnum::BitwiseOR => operation_name = "or",
                ast::BinaryOperationEnum::BitwiseXOR => operation_name = "xor",
                ast::BinaryOperationEnum::AddressOf => {
                    if rhs_name != "IDENTIFIER" {
                        panic!("[{}:{} {}] the # address operator can only be used on a variable",
                        node.get_line(), node.get_column(), file.display());
                    }
                    let var_name: String = binary_operation_node
                        .rhs
                        .as_any()
                        .downcast_ref::<ast::IdentifierNode>()
                        .unwrap()
                        .identifier
                        .clone();
                    if !variables.contains_key(&var_name) {
                        panic!("[{}:{} {}] cannot get address of unknown variable {}", binary_operation_node.get_line(), binary_operation_node.get_column(), file.display(), var_name)
                    }

                    let var_address: String = variables[&var_name].clone();
                    if var_address.chars().last().unwrap() != '!' {
                        lines.push(format!("mov {},{}", var_address, destination));
                    } else {
                        let mut resolved_var_address: String = var_address;
                        resolved_var_address.pop();
                        resolved_var_address.push(destination);
                        lines.push(resolved_var_address);
                    }
                    return;
                }

                ast::BinaryOperationEnum::Equal => {operation_name = "jme"; is_logical_operation = true;},
                ast::BinaryOperationEnum::Unequal => {operation_name = "jmne"; is_logical_operation = true;},
                ast::BinaryOperationEnum::Greater => {operation_name = "jmb"; is_logical_operation = true;},
                ast::BinaryOperationEnum::GreaterOrEqual => {operation_name = "jmbe"; is_logical_operation = true;},
                ast::BinaryOperationEnum::Smaller => {operation_name = "jml"; is_logical_operation = true;},
                ast::BinaryOperationEnum::SmallerOrEqual => {operation_name = "jmle"; is_logical_operation = true;},

                _ => panic!("[{}:{} {}] unhandled operator {:?}", node.get_line(), node.get_column(), file.display(), binary_operation_node.operation)
            }

            if is_logical_operation {
                let l1: usize = *label_i;
                *label_i += 1;
                let l2: usize = *label_i;
                *label_i += 1;
                lines.push(format!("{} B,C,l{}", operation_name, l1));
                lines.push(format!("mov 0,{}", destination));
                lines.push(format!("jmp l{}", l2));
                lines.push(format!("label l{}:", l1));
                lines.push(format!("mov 1,{}", destination));
                lines.push(format!("label l{}:", l2));
            } else {
                let operation_destination: String = format!(",{}", destination);
                lines.push(format!("{} B,C{}", operation_name, if is_source_d {""} else {operation_destination.as_str()}));
                if is_source_d {
                    lines.push(format!("mov D,{}", destination));
                }
            }
        },

        _ => panic!("[{}:{} {}] unexpected {} token in binary expression", node.get_line(), node.get_column(), file.display(), node.debug())
    }
}

fn codegen_return(lines: &mut Vec<String>, functions: &mut HashMap<String, ast::FunctionNode>, function_name: &str) {
    if function_name.eq("main") {
        lines.push("halt".to_string());
    } else {
        lines.push("pop B".to_string());
        lines.push("pop A".to_string());
        for _ in 0..functions[function_name].parameters.len() {
            lines.push("pop D".to_string());
        }
        lines.push("mov B,IP".to_string());
    }
}

fn codegen_block(file: PathBuf, program: Rc<dyn ast::ASTNodeTrait>, lines: &mut Vec<String>, variables: &mut HashMap<String, String>, directives: &mut Vec<String>, label_i: &mut usize, functions: &mut HashMap<String, ast::FunctionNode>, variable_call_frame_offset: &mut usize, function_name: &str, global: bool) {
    let mut local_variables: Vec<String> = vec![];

    for node in program.get_children() {
        let node_name: String = node.get_name();
        match node_name.as_str() {
            "PROGRAM" => {
                let program_node: ast::ProgramNode = node
                    .as_any()
                    .downcast_ref::<ast::ProgramNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &ProgramNode")
                    .clone();
                codegen_block(program_node.file, node, lines, variables, directives, label_i, functions, variable_call_frame_offset, function_name, true);
            }

            "BLOCK" => {
                if global {
                    panic!("[{}:{} {}] a block can only be created in a function body", node.get_line(), node.get_column(), file.display())
                }
                codegen_block(file.clone(), node, lines, variables, directives, label_i, functions, variable_call_frame_offset, function_name, false);
            }

            "DECLARATION" => {
                let declaration_node: ast::DeclarationNode = node
                    .as_any()
                    .downcast_ref::<ast::DeclarationNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &DeclarationNode")
                    .clone();
                if variables.contains_key(&declaration_node.identifier) {
                    panic!("[{}:{} {}] redeclared variable {}", declaration_node.get_line(), declaration_node.get_column(), file.display(), declaration_node.identifier)
                }
                codegen_binary_operation(file.clone(), declaration_node.value.clone(), lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                local_variables.push(declaration_node.identifier.clone());
                variables.insert(declaration_node.identifier.clone(), format!("add A,{},!", variable_call_frame_offset));
                *variable_call_frame_offset += 2;
                lines.push("push D".to_string());
            },

            "DEFINITION" => {
                if global {
                    panic!("[{}:{} {}] you can only declare, and not define a global variable", node.get_line(), node.get_column(), file.display())
                }
                let definition_node: ast::DefinitionNode = node
                    .as_any()
                    .downcast_ref::<ast::DefinitionNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &DefinitionNode")
                    .clone();
                if !variables.contains_key(&definition_node.identifier) {
                    panic!("[{}:{} {}] cannot define unknown variable {}, did you mean to declare it?",
                    definition_node.get_line(), definition_node.get_column(), file.display(), definition_node.identifier)
                }
                codegen_binary_operation(file.clone(), definition_node.value.clone(), lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                let address_operation_node: Rc<ast::BinaryOperationNode> = Rc::new(ast::BinaryOperationNode {
                    line: definition_node.get_line(),
                    column: definition_node.get_column(),
                    lhs: None,
                    rhs: Rc::new(ast::IdentifierNode {
                        line: definition_node.get_line(),
                        column: definition_node.get_column(),
                        identifier: definition_node.identifier
                    }),
                    operation: ast::BinaryOperationEnum::AddressOf
                });
                codegen_binary_operation(file.clone(), address_operation_node, lines, variables, directives, OperationSideEnum::Left, label_i, functions);
                lines.push("save B,D".to_string());
            },

            "UNBOUNDED_LOOP" => {
                if global {
                    panic!("[{}:{} {}] an unbounded can only be created in a function body", node.get_line(), node.get_column(), file.display())
                }
                let unbounded_loop_node: ast::UnboundedLoopNode = node
                    .as_any()
                    .downcast_ref::<ast::UnboundedLoopNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &UnboundedLoopNode")
                    .clone();
                codegen_binary_operation(file.clone(), unbounded_loop_node.condition.clone(), lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                let label2: usize = lines.len();
                let label2_i: usize = *label_i;
                lines.push(format!("label l{}:", *label_i));
                *label_i += 1;
                codegen_block(file.clone(), unbounded_loop_node.block, lines, variables, directives, label_i, functions, variable_call_frame_offset, function_name, false);
                codegen_binary_operation(file.clone(), unbounded_loop_node.condition, lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                lines.push(format!("jmne D,0,l{}", label2_i));
                lines.insert(label2, format!("jme D,0,l{}", *label_i));
                lines.push(format!("label l{}:", *label_i));
                *label_i += 1;
            },

            "CONDITIONAL_STATEMENT" => {
                if global {
                    panic!("[{}:{} {}] a conditional statement can only be created in a function body", node.get_line(), node.get_column(), file.display())
                }
                let conditional_statement_node: ast::ConditionalStatementNode = node
                    .as_any()
                    .downcast_ref::<ast::ConditionalStatementNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &ConditionalStatementNode")
                    .clone();
                let has_else_block: bool = conditional_statement_node.else_block.is_some();
                let else_label: usize = *label_i;
                *label_i += 1;
                let end_label: usize = *label_i;
                *label_i += 1;

                codegen_binary_operation(file.clone(), conditional_statement_node.condition, lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                lines.push(format!("jme D,0,l{}", if has_else_block {else_label} else {end_label}));
                codegen_block(file.clone(), conditional_statement_node.if_block, lines, variables, directives, label_i, functions, variable_call_frame_offset, function_name, false);

                if has_else_block {
                    lines.push(format!("jmp l{}", end_label));
                    lines.push(format!("label l{}:", else_label));
                    codegen_block(file.clone(), conditional_statement_node.else_block.unwrap(), lines, variables, directives, label_i, functions, variable_call_frame_offset, function_name, false);
                }
                lines.push(format!("label l{}:", end_label));
            },

            "FUNCTION" => {
                if !global {
                    panic!("[{}:{} {}] a function must be declared in the global scope", node.get_line(), node.get_column(), file.display())
                }
                let function_node: ast::FunctionNode = node
                    .as_any()
                    .downcast_ref::<ast::FunctionNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &FunctionNode")
                    .clone();
                let new_function_name: String = function_node.identifier.clone();
                if functions.contains_key(&new_function_name) {
                    panic!("[{}:{} {}] you cannot redefine a function: function '{}' redefined",
                    function_node.get_line(), function_node.get_column(), file.display(), new_function_name)
                }
                functions.insert(new_function_name.clone(), function_node.clone());

                lines.push(format!("label f{}:", new_function_name));
                if !new_function_name.eq("main") {
                    lines.push("pop A".to_string());
                }
                let mut parameter_i: usize = 0;
                let mut scope_variables: HashMap<String, String> = variables.clone(); 
                while parameter_i < function_node.parameters.len() {
                    scope_variables.insert(function_node.parameters[parameter_i].identifier.clone(),
                        format!("add A,{},!", parameter_i * 2));
                    parameter_i += 1;
                }
                codegen_block(file.clone(), function_node.block, lines, &mut scope_variables, directives, label_i, functions, &mut if new_function_name.eq("main") {
                    0
                } else {
                    (function_node.parameters.len() + 2) * 2
                }, &new_function_name, false);
                codegen_return(lines, functions, &new_function_name);
            },

            "CALL" => {
                if global {
                    panic!("[{}:{} {}] a function can only be called in a function body", node.get_line(), node.get_column(), file.display())
                }
                let call_node: ast::CallNode = node
                    .as_any()
                    .downcast_ref::<ast::CallNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &CallNode")
                    .clone();
                if !functions.contains_key(&call_node.function) {
                    panic!("[{}:{} {}] cannot call an unknown function {} (not yet declared?)", call_node.line, call_node.column, file.display(), call_node.function)
                }
                let arguments: Vec<Rc<dyn ast::ASTNodeTrait>> = call_node.arguments.clone();
                let function: ast::FunctionNode = functions[&call_node.function].clone();
                if function.parameters.len() > arguments.len() {
                    panic!("[{}:{} {}] invalid function call to {}: last {} parameters are missing", call_node.line, call_node.column, file.display(), function_name, function.parameters.len() - arguments.len())
                }
                if function.parameters.len() < arguments.len() {
                    panic!("[{}:{} {}] invalid function call to {}: last {} parameters are unneeded", call_node.line, call_node.column, file.display(), function_name, arguments.len() - function.parameters.len())
                }

                let mut argument_i: usize = 0;
                while argument_i < arguments.len() {
                    // no need to do any datatype static checking for now, we just have 1 i16 datatype lol
                    codegen_binary_operation(file.clone(), arguments[argument_i].clone(), lines, variables, directives, OperationSideEnum::Root, label_i, functions);
                    lines.push("push D".to_string()); // push arg val
                    argument_i += 1;
                }

                lines.push("add SS,SO,C".to_string());
                lines.push(format!("sub C,{},C", arguments.len() * 2));
                lines.push("push A".to_string()); // previous call frame offset addr
                lines.push("add IP,3,B".to_string()); // calculate addr after call
                lines.push("push B".to_string()); // push addr after call
                lines.push("push C".to_string()); // current call frame offset addr
                lines.push(format!("jmp f{}", call_node.function)); // call
            },

            "ASM" => {
                let asm_node: ast::ASMNode = node
                    .as_any()
                    .downcast_ref::<ast::ASMNode>()
                    .expect("failed to downcast Rc<dyn ast::ASTNodeTrait> to &ASMNode")
                    .clone();
                let asm: String = asm_node.asm.clone();
                let mut i: usize = 0;
                let mut line: String = String::new();
                let mut variable_register: OperationSideEnum = OperationSideEnum::Left;

                while i < asm.len() {
                    let c: char = asm.chars().nth(i).unwrap();
                    if c == '{' {
                        let mut closed: bool = false;
                        let mut var_name: String = String::new();
                        i += 1;
                        while i < asm.len() {
                            let c2: char = asm.chars().nth(i).unwrap();
                            if c2 == '}' {
                                closed = true;
                                break;
                            }
                            var_name.push(c2);
                            i += 1;
                        }
                        if !closed {
                            panic!("[{}] unclosed variable in asm statement, received EOF", file.display())
                        }

                        if !variables.contains_key(&var_name) {
                            panic!("[{}:{} {}] unknown variable {} in asm statement", asm_node.get_line(), asm_node.get_column(), file.display(), var_name)
                        }
                        let address_operation_node: Rc<ast::BinaryOperationNode> = Rc::new(ast::BinaryOperationNode {
                            line: asm_node.get_line(),
                            column: asm_node.get_column() + i,
                            lhs: None,
                            rhs: Rc::new(ast::IdentifierNode {
                                line: asm_node.get_line(),
                                column: asm_node.get_column() + i,
                                identifier: var_name
                            }),
                            operation: ast::BinaryOperationEnum::AddressOf
                        });
                        codegen_binary_operation(file.clone(), address_operation_node, lines, variables, directives, variable_register.clone(), label_i, functions);
                        line.push(get_operation_side_register(variable_register.clone()));
                        match variable_register {
                            OperationSideEnum::Left => { variable_register = OperationSideEnum::Right; }
                            OperationSideEnum::Right => { variable_register = OperationSideEnum::Root; }
                            _ => {}
                        }
                    } else {
                        line.push(c);
                    }
                    i += 1;
                }
                lines.push(line);
            }

            "RETURN" => {
                if global {
                    panic!("[{}:{} {}] a return statement can only be created in a function body", node.get_line(), node.get_column(), file.display())
                }
                codegen_return(lines, functions, function_name);
            }

            _ => panic!("[{}:{} {}] unimplemented AST node codegen: {}", node.get_line(), node.get_column(), file.display(), node.debug())
        }
    }

    if !global {
        for local_variable in local_variables {
            variables.remove(&local_variable);
            lines.push("pop D".to_string());
        }
    }
}

pub fn codegen(program: Rc<ast::ProgramNode>) -> String {
    let mut lines: Vec<String> = vec!["mov 16384,A".to_string(), "jmp fmain".to_string()];
    let mut variables: HashMap<String, String> = HashMap::new();
    let mut directives: Vec<String> = vec![];
    let mut functions: HashMap<String, ast::FunctionNode> = HashMap::new();
    let mut label_i: usize = 0;
    codegen_block(program.file.clone(), program, &mut lines, &mut variables, &mut directives, &mut label_i, &mut functions, &mut 0, "", true);
    lines.join("\n")
}

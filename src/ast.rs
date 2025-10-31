use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::LazyLock;

use crate::token;

pub trait ASTNodeTrait {
    fn get_line(&self) -> usize;
    fn get_column(&self) -> usize;
    fn get_name(&self) -> String;
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>>;
    fn debug(&self) -> String;
    fn as_any(&self) -> &dyn Any;
}

pub struct ASTNode {
    pub(crate) name: String,
    pub(crate) line: usize,
    pub(crate) column: usize
}

impl ASTNodeTrait for ASTNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        self.name.clone()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{}", self.get_name(), self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct ProgramNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) file: PathBuf,
    pub(crate) imported_files: HashSet<PathBuf>,
    pub(crate) statements: Vec<Rc<dyn ASTNodeTrait>>
}

impl ASTNodeTrait for ProgramNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "PROGRAM".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        self.statements.clone()
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.file.display())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct BlockNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) statements: Vec<Rc<dyn ASTNodeTrait>>
}

impl ASTNodeTrait for BlockNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "BLOCK".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        self.statements.clone()
    }
    fn debug(&self) -> String {
        format!("{} {}:{}", self.get_name(), self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct IntegerLiteralNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) number: u16
}

impl ASTNodeTrait for IntegerLiteralNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "INTEGER_LITERAL".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.number)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct IdentifierNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) identifier: String
}

impl ASTNodeTrait for IdentifierNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "IDENTIFIER".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BinaryOperationEnum {
    Addition,
    Subtraction,
    Multiplication,
    FloorDivision,
    BitwiseAND,
    BitwiseOR,
    BitwiseXOR,
    BitShiftLeft,
    BitShiftRight,
    AddressOf,
    
    Equal,
    Unequal,
    Greater,
    GreaterOrEqual,
    Smaller,
    SmallerOrEqual
}

#[derive(Clone)]
pub struct BinaryOperationNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) lhs: Option<Rc<dyn ASTNodeTrait>>,
    pub(crate) rhs: Rc<dyn ASTNodeTrait>,
    pub(crate) operation: BinaryOperationEnum
}

impl ASTNodeTrait for BinaryOperationNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "BINARY_OPERATION".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        let mut v: Vec<Rc<dyn ASTNodeTrait>> = vec![self.rhs.clone()];
        if self.lhs.is_some() {
            v.push(self.lhs.clone().unwrap());
        }
        v
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {:?}", self.get_name(), self.line, self.column, self.operation)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct DeclarationNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) datatype: token::DatatypeEnum,
    pub(crate) identifier: String,
    pub(crate) value: Rc<dyn ASTNodeTrait>
}

impl ASTNodeTrait for DeclarationNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "DECLARATION".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![self.value.clone()]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {:?} {}", self.get_name(), self.line, self.column, self.datatype, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct DefinitionNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) identifier: String,
    pub(crate) value: Rc<dyn ASTNodeTrait>
}

impl ASTNodeTrait for DefinitionNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "DEFINITION".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![self.value.clone()]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct DirectiveNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) directive: String
}

impl ASTNodeTrait for DirectiveNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "DIRECTIVE".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.directive)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct ConditionalStatementNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) condition: Rc<dyn ASTNodeTrait>,
    pub(crate) if_block: Rc<BlockNode>,
    pub(crate) else_block: Option<Rc<BlockNode>>,
}

impl ASTNodeTrait for ConditionalStatementNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "CONDITIONAL_STATEMENT".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        let mut children: Vec<Rc<dyn ASTNodeTrait>> = vec![self.condition.clone(), self.if_block.clone()];
        if self.else_block.is_some() {
            children.push(self.else_block.as_ref().unwrap().clone());
        }
        children
    }
    fn debug(&self) -> String {
        format!("{} {}:{}", self.get_name(), self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct UnboundedLoopNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) condition: Rc<dyn ASTNodeTrait>,
    pub(crate) block: Rc<BlockNode>,
}

impl ASTNodeTrait for UnboundedLoopNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "UNBOUNDED_LOOP".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![self.condition.clone(), self.block.clone()]
    }
    fn debug(&self) -> String {
        format!("{} {}:{}", self.get_name(), self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct FunctionParameterNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) identifier: String,
    pub(crate) datatype: token::DatatypeEnum
}

impl ASTNodeTrait for FunctionParameterNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "FUNCTION_PARAMETER".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {:?} {}", self.get_name(), self.line, self.column, self.datatype, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct FunctionNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) identifier: String,
    pub(crate) parameters: Vec<Rc<FunctionParameterNode>>,
    pub(crate) block: Rc<BlockNode>,
}

impl ASTNodeTrait for FunctionNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "FUNCTION".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        let mut children: Vec<Rc<dyn ASTNodeTrait>> = vec![];
        for argument in &self.parameters {
            children.push(argument.clone());
        }
        children.push(self.block.clone());
        children
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct ReturnNode {
    pub(crate) line: usize,
    pub(crate) column: usize
}

impl ASTNodeTrait for ReturnNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "RETURN".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{}", self.get_name(), self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct CallNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) function: String,
    pub(crate) arguments: Vec<Rc<dyn ASTNodeTrait>>
}

impl ASTNodeTrait for CallNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "CALL".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        self.arguments.clone()
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.function)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone)]
pub struct ASMNode {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) asm: String
}

impl ASTNodeTrait for ASMNode {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "ASM".to_string()
    }
    fn get_children(&self) -> Vec<Rc<dyn ASTNodeTrait>> {
        vec![]
    }
    fn debug(&self) -> String {
        format!("{} {}:{} {}", self.get_name(), self.line, self.column, self.asm)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub static OPERATOR_PRECEDENCE: LazyLock<HashMap<&str, u8>> = LazyLock::new(|| {
    HashMap::from([
        ("LOGICAL_EQUAL", 0),
        ("LOGICAL_NOT_EQUAL", 0),
        ("LOGICAL_SMALLER", 1),
        ("LOGICAL_SMALLER_OR_EQUAL", 1),
        ("LOGICAL_GREATER", 1),
        ("LOGICAL_GREATER_OR_EQUAL", 1),
        ("BITWISE_XOR", 2),
        ("BITWISE_OR", 3),
        ("BITWISE_AND", 4),
        ("BIT_SHIFT_LEFT", 5),
        ("BIT_SHIFT_RIGHT", 5),
        ("ADDITION", 6),
        ("SUBTRACTION", 6),
        ("MULTIPLICATION", 7),
        ("FLOOR_DIVISION", 7),
        ("ADDRESS_OF", 8)
    ])
});

pub static OPERATOR_ENUM_MAP: LazyLock<HashMap<&str, BinaryOperationEnum>> = LazyLock::new(|| {
    HashMap::from([
        ("LOGICAL_EQUAL", BinaryOperationEnum::Equal),
        ("LOGICAL_NOT_EQUAL", BinaryOperationEnum::Unequal),
        ("LOGICAL_SMALLER", BinaryOperationEnum::Smaller),
        ("LOGICAL_SMALLER_OR_EQUAL", BinaryOperationEnum::SmallerOrEqual),
        ("LOGICAL_GREATER", BinaryOperationEnum::Greater),
        ("LOGICAL_GREATER_OR_EQUAL", BinaryOperationEnum::GreaterOrEqual),
        ("BITWISE_XOR", BinaryOperationEnum::BitwiseXOR),
        ("BITWISE_OR", BinaryOperationEnum::BitwiseOR),
        ("BITWISE_AND", BinaryOperationEnum::BitwiseAND),
        ("BIT_SHIFT_LEFT", BinaryOperationEnum::BitShiftLeft),
        ("BIT_SHIFT_RIGHT", BinaryOperationEnum::BitShiftRight),
        ("ADDITION", BinaryOperationEnum::Addition),
        ("SUBTRACTION", BinaryOperationEnum::Subtraction),
        ("MULTIPLICATION", BinaryOperationEnum::Multiplication),
        ("FLOOR_DIVISION", BinaryOperationEnum::FloorDivision),
        ("ADDRESS_OF", BinaryOperationEnum::AddressOf)
    ])
});

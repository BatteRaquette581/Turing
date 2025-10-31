use std::any::Any;
use std::collections::HashMap;
use std::sync::LazyLock;

pub trait TokenTrait {
    fn get_line(&self) -> usize;
    fn get_column(&self) -> usize;
    fn get_name(&self) -> String;
    fn debug(&self) -> String;
    fn as_any(&self) -> &dyn Any;
}

pub struct Token {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) name: String
}

impl TokenTrait for Token {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        self.name.clone()
    }
    fn debug(&self) -> String  {
        format!("{} {}:{}", self.name, self.line, self.column)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct StringToken {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) value: String
}

impl TokenTrait for StringToken {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "STRING".to_string()
    }
    fn debug(&self) -> String {
        format!("STRING {}:{} {}", self.line, self.column, self.value)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct IdentifierToken {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) identifier: String
}

impl TokenTrait for IdentifierToken {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "IDENTIFIER".to_string()
    }
    fn debug(&self) -> String {
        format!("IDENTIFIER {}:{} {}", self.line, self.column, self.identifier)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct KeywordToken {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) keyword: String
}

impl TokenTrait for KeywordToken {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "KEYWORD".to_string()
    }
    fn debug(&self) -> String {
        format!("KEYWORD {}:{} {}", self.line, self.column, self.keyword)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct IntegerLiteralToken {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) number: u16
}

impl TokenTrait for IntegerLiteralToken {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "INTEGER_LITERAL".to_string()
    }
    fn debug(&self) -> String {
        format!("INTEGER_LITERAL {}:{} {}", self.line, self.column, self.number)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DatatypeEnum {
    I16,
}

pub struct DatatypeToken {
    pub(crate) line: usize,
    pub(crate) column: usize,
    pub(crate) datatype: DatatypeEnum
}

impl TokenTrait for DatatypeToken {
    fn get_line(&self) -> usize {
        self.line
    }
    fn get_column(&self) -> usize {
        self.column
    }
    fn get_name(&self) -> String {
        "DATATYPE".to_string()
    }
    fn debug(&self) -> String {
        format!("DATATYPE {}:{} {:?}", self.line, self.column, self.datatype)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub static DATATYPE_MAP: LazyLock<HashMap<&str, DatatypeEnum>> = LazyLock::new(|| {
    HashMap::from([
        ("i16", DatatypeEnum::I16),
    ])
});

pub const KEYWORD_MAP: [&str; 10] = [
    "if",
    "else",
    "while",
    "true",
    "false",
    "asm",
    "proc",
    "call",
    "return",
    "include"
];

use std::path::PathBuf;
use std::rc::Rc;

use crate::token;


fn parse_string(file: PathBuf, code: &String, tokens: &mut Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, line: &mut usize, column: &mut usize) {
    let mut backslash: bool = false;
    let mut closed: bool = false;
    let mut value: String = String::new();
    let quote: char = code.chars().nth(*i).unwrap();
    *column += 1;
    *i += 1;
    
    while *i < code.len() {
        let mut c: char = code.chars().nth(*i).unwrap();
        if quote == c && !backslash {
            closed = true;
            break;
        }
        if backslash {
            let mut escaped: bool = false;
            if c == 'n' {
                escaped = true;
                c = '\n';
            } else if c == 't' {
                escaped = true;
                c = '\t';
            } else if c == '\'' {
                escaped = true;
                c = '\'';
            } else if c == '\"' {
                escaped = true;
                c = '\"';
            } else if c == '\\' {
                escaped = true;
                c = '\\';
            }
            if escaped {
                value.pop();
                *column -= 1;
            }
        }
        if c == '\n' {
            if backslash {
                backslash = false;
            } else {
                break;
            }
        } else if c == '\\' {
            backslash = true;
        } else {
            backslash = false;
        }
        value.push(c);
        *column += 1;
        *i += 1;
    }

    if !closed {
        panic!("[{}:{} {}] error while parsing string: unclosed string", *line, *column, file.display())
    }
    *column += 1;
    *i += 1;
    tokens.push(Rc::new(token::StringToken {line: *line, column: *column, value}));
}

fn parse_integer_literal(code: &String, tokens: &mut Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, line: &usize, column: &mut usize) {
    let mut s: String = String::new();
    while *i < code.len() {
        let c: char = code.chars().nth(*i).unwrap();
        if !('0' <= c && c <= '9') {
            break;
        }
        *i += 1;
        s.push(c);
        *column += 1;
    }

    let integer_literal = token::IntegerLiteralToken {line: *line, column: *column, number: s.parse::<u16>().unwrap()};
    tokens.push(Rc::new(integer_literal));
}

fn parse_identifier_and_keywords(code: &String, tokens: &mut Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, line: &usize, column: &mut usize) {
    let mut s: String = String::new();
    let mut c: char = code.chars().nth(*i).unwrap();
    if ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || (c == '_') {
        s.push(c);
        *i += 1;
        *column += 1;
    }
    while *i < code.len() {
        c = code.chars().nth(*i).unwrap();
        if !(('0' <= c && c <= '9') || ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || (c == '_')) {
            break;
        }
        *i += 1;
        s.push(c);
        *column += 1;
    }

    if token::KEYWORD_MAP.contains(&s.as_str()) {
        let keyword = token::KeywordToken {line: *line, column: *column, keyword: s};
        tokens.push(Rc::new(keyword));
    } else if token::DATATYPE_MAP.contains_key(s.as_str()) {
        let datatype = token::DatatypeToken {line: *line, column: *column, datatype: token::DATATYPE_MAP
            .get(s.as_str())
            .unwrap()
            .clone()
        };
        tokens.push(Rc::new(datatype));
    } else {
        let identifier = token::IdentifierToken {line: *line, column: *column, identifier: s};
        tokens.push(Rc::new(identifier));
    }
}

macro_rules! create_token_symbol {
    ($i:ident, $code:ident, $token:ident, $line:ident, $column:ident, $s:literal) => {
        $token = token::Token {line: *$line, column: *$column, name: $s.to_string()};
        *$i += 1;
        *$column += 1;
    };
    ($i:ident, $code:ident, $token:ident, $line:ident, $column:ident, $s:literal, $c2:literal, $s2:literal) => {
        if *$i < $code.len() {
            if $code.chars().nth(*$i + 1).unwrap() == $c2 {
                $token = token::Token {line: *$line, column: *$column, name: $s2.to_string()};
                *$i += 2;
                *$column += 2;
            } else {
                $token = token::Token {line: *$line, column: *$column, name: $s.to_string()};
                *$i += 1;
                *$column += 1;
            }
        } else {
            $token = token::Token {line: *$line, column: *$column, name: $s.to_string()};
            *$i += 1;
            *$column += 1;
        }
    };
    ($i:ident, $code:ident, $token:ident, $line:ident, $column:ident, $s:literal, $c2:literal, $s2:literal, $c3:literal, $s3:literal) => {
        if *$i < $code.len() {
            if $code.chars().nth(*$i + 1).unwrap() == $c2 {
                $token = token::Token {line: *$line, column: *$column, name: $s2.to_string()};
                *$i += 2;
                *$column += 2;
            } else if $code.chars().nth(*$i + 1).unwrap() == $c3 {
                $token = token::Token {line: *$line, column: *$column, name: $s3.to_string()};
                *$i += 2;
                *$column += 2;
            } else {
                $token = token::Token {line: *$line, column: *$column, name: $s.to_string()};
                *$i += 1;
                *$column += 1;
            }
        } else {
            $token = token::Token {line: *$line, column: *$column, name: $s.to_string()};
            *$i += 1;
            *$column += 1;
        }
    };
}

fn parse_operators_and_symbols(file: PathBuf, code: &String, tokens: &mut Vec<Rc<dyn token::TokenTrait>>, i: &mut usize, line: &usize, column: &mut usize, comment: &mut bool) {
    let c: char = code.chars().nth(*i).unwrap();
    if *comment {
        if *i < code.len() && c == '*' {
            if code.chars().nth(*i + 1).unwrap() == '/' {
                *i += 1;
                *column += 1;
                *comment = false;
            }
        }
        return;
    }

    let mut token: token::Token = token::Token { line: 0, column: 0, name: String::new() };
    match c {
        ':' => {
            create_token_symbol!(i, code, token, line, column, "COLON");
        },
        ';' => {
            create_token_symbol!(i, code, token, line, column, "SEMICOLON");
        },
        '=' => {
            create_token_symbol!(i, code, token, line, column, "EQUAL_SIGN", '=', "LOGICAL_EQUAL");
        },
        '(' => {
            create_token_symbol!(i, code, token, line, column, "PARENTHESES_OPEN");
        },
        ')' => {
            create_token_symbol!(i, code, token, line, column, "PARENTHESES_CLOSED");
        },
        '{' => {
            create_token_symbol!(i, code, token, line, column, "BRACES_OPEN");
        },
        '}' => {
            create_token_symbol!(i, code, token, line, column, "BRACES_CLOSED");
        },
        '!' => {
            if *i < code.len() {
                if code.chars().nth(*i + 1).unwrap() == '=' {
                    *i += 1;
                    *column += 1;
                    create_token_symbol!(i, code, token, line, column, "LOGICAL_NOT_EQUAL");
                } else {
                    panic!("[{}:{} {}] error while parsing operators and symbols: the ! logical NOT symbol is not supported, consider using '== false' instead", *line, *column, file.display())
                }
            } else {
                panic!("[{}:{} {}] error while parsing operators and symbols: the ! logical NOT symbol is not supported, consider using '== false' instead", *line, *column, file.display())
            }
        },
        '<' => {
            create_token_symbol!(i, code, token, line, column, "LOGICAL_SMALLER", '=', "LOGICAL_SMALLER_OR_EQUAL", '<', "BIT_SHIFT_LEFT");
        },
        '>' => {
            create_token_symbol!(i, code, token, line, column, "LOGICAL_GREATER", '=', "LOGICAL_GREATER_OR_EQUAL", '>', "BIT_SHIFT_RIGHT");
        },
        '+' => {
            create_token_symbol!(i, code, token, line, column, "ADDITION");
        },
        '-' => {
            create_token_symbol!(i, code, token, line, column, "SUBTRACTION");
        },
        '*' => {
            create_token_symbol!(i, code, token, line, column, "MULTIPLICATION");
        },
        '/' => {
            if *i < code.len() {
                if code.chars().nth(*i + 1).unwrap() == '/' {
                    *i += 1;
                    *column += 1;
                    create_token_symbol!(i, code, token, line, column, "FLOOR_DIVISION");
                } else if code.chars().nth(*i + 1).unwrap() == '*' {
                    *i += 1;
                    *column += 1;
                    *comment = true;
                } else {
                    panic!("[{}:{} {}] error while parsing operators and symbols: the / division symbol is not supported, did you mean // for floor division? (requires directive fp8)", *line, *column, file.display())
                }
            } else {
                panic!("[{}:{} {}] error while parsing operators and symbols: the / division symbol is not supported, did you mean // for floor division? (requires directive fp8)", *line, *column, file.display())
            }
        },
        '&' => {
            create_token_symbol!(i, code, token, line, column, "BITWISE_AND", '&', "LOGICAL_AND");
        },
        '|' => {
            create_token_symbol!(i, code, token, line, column, "BITWISE_OR", '|', "LOGICAL_OR");
        },
        '^' => {
            create_token_symbol!(i, code, token, line, column, "BITWISE_XOR");
        },
        ',' => {
            create_token_symbol!(i, code, token, line, column, "COMMA");
        },
        '#' => {
            create_token_symbol!(i, code, token, line, column, "ADDRESS_OF");
        },
        _ => {
            panic!("[{}:{} {}] error while parsing operators and symbols: unknown symbol {:?}", *line, *column, file.display(), c);
        }
    }
    if !(*comment) {
        tokens.push(Rc::new(token));
    }
}

pub fn lexer(code: &String, file: PathBuf) -> Vec<Rc<dyn token::TokenTrait>> {
    let mut tokens: Vec<Rc<dyn token::TokenTrait>> = Vec::new();
    let mut comment: bool = false;
    let mut i: usize = 0;
    let mut line: usize = 1;
    let mut column: usize = 0;

    while i < code.len() {
        if comment {
            parse_operators_and_symbols(file.clone(), code, &mut tokens, &mut i, &line, &mut column, &mut comment);
            i += 1;
        } else {
            let c: char = code.chars().nth(i).unwrap();
            if c == '\n' {
                line += 1;
                i += 1;
                column = 0;
            } else if (c == ' ') || (c == '\t') || (c == '\r') {
                i += 1;
                column += 1;
            } else if (c == '\'') || (c == '"') {
                parse_string(file.clone(), code, &mut tokens, &mut i, &mut line, &mut column);
            } else if '0' <= c && c <= '9' {
                parse_integer_literal(code, &mut tokens, &mut i, &line, &mut column);
            } else if ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || (c == '_') {
                parse_identifier_and_keywords(code, &mut tokens, &mut i, &line, &mut column);
            } else {
                parse_operators_and_symbols(file.clone(), code, &mut tokens, &mut i, &line, &mut column, &mut comment);
            }
        }
    }

    if comment {
        panic!("[{}] error while parsing comment: unclosed comment at EOF", file.display())
    }

    tokens
}

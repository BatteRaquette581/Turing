mod ast;
mod codegen;
mod lexer;
mod parser;
mod token;

use clap::Parser;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;


#[derive(Parser, Debug)]
#[command(
    name = "turing",
    version,
    about = "A simple C-like imperative and procedural programming language designed to compile ZASM (assembly for a game named ZINCBox)."
)]
struct ClapArguments {
    /// Source file path
    file: PathBuf,

    /// Optional output file, do not specify to print in the terminal
    #[arg(short, long, value_name = "path")]
    output: Option<PathBuf>,

    /// Only lexer output
    #[arg(long)]
    lexer: bool,
    /// Only parser output
    #[arg(long)]
    parser: bool,
}

fn output_parsed_node(output: &mut String, node: Rc<dyn ast::ASTNodeTrait>, depth: usize) {
    output.push_str(&format!("{} {}\n", ">".repeat(depth), node.debug()));
    let new_depth: usize = depth + 1;
    for child in node.get_children() {
        output_parsed_node(output, child, new_depth);
    }
}

fn output_to_file(output_path: Option<PathBuf>, output: String) {
    if let Some(path) = output_path {
        fs::write(&path, output)
            .expect(format!("failed to write to output file {}", path.display()).as_str());
    } else {
        println!("{}", output);
    }
}

fn main() {
    let cli = ClapArguments::parse();
    
    if !cli.file.exists() {
        panic!("failed to open {}: doesn't exist", cli.file.display())
    }
    if !cli.file.is_file() {
        panic!("failed to open {}: is not a file", cli.file.display())
    }
    if cli.output.is_some() {
        if !(&cli.output.as_ref().unwrap().exists()) {
            fs::File::create_new(cli.output.as_ref().unwrap().as_os_str())
                .expect(&format!("failed to create non-existent output file {}", cli.output.as_ref().unwrap().display()));
        }
        if !(&cli.output.as_ref().unwrap().is_file()) {
            panic!("invalid output file {}: is not a file", cli.output.unwrap().display())
        }
    }

    let mut output: String = String::new();
    let contents: String = fs::read_to_string(&cli.file)
        .expect(format!("failed to read file {}", cli.file.display()).as_str());

    let tokens: Vec<Rc<dyn token::TokenTrait>> = lexer::lexer(&contents, cli.file.clone());
    if cli.lexer {
        tokens.iter().for_each(|token| output.push_str(&token.debug()));
        output_to_file(cli.output, output);
        return;
    }

    let program: Rc<ast::ProgramNode> = parser::parser(&tokens, cli.file, HashSet::new());
    if cli.parser {
        output_parsed_node(&mut output, program, 0);
        output_to_file(cli.output, output);
        return;
    }

    output = codegen::codegen(program);
    output_to_file(cli.output, output);
}

mod ast;
mod codegen;
mod error;
mod lexer;
mod parser;
mod semantic;

use std::env;
use std::fs;
use std::process;

use codegen::CodeGen;
use error::SSError;
use lexer::Lexer;
use parser::Parser;
use semantic::SemanticAnalyzer;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("SimpleScript Compiler (ssc) v0.1.0");
        eprintln!("Usage: ssc <file.ss> [--emit-rust] [--output <file.rs>]");
        eprintln!("");
        eprintln!("Options:");
        eprintln!("  --emit-rust       Print generated Rust code to stdout");
        eprintln!("  --output <file>   Write generated Rust code to file");
        eprintln!("  --run             Compile and run the generated Rust code");
        process::exit(1);
    }

    let source_path = &args[1];
    let emit_rust = args.contains(&"--emit-rust".to_string());
    let run = args.contains(&"--run".to_string());

    let output_path = args
        .iter()
        .position(|a| a == "--output")
        .and_then(|i| args.get(i + 1))
        .cloned();

    // Read source file
    let source = match fs::read_to_string(source_path) {
        Ok(s) => s,
        Err(_) => {
            eprintln!("{}", SSError::FileNotFound {
                path: source_path.clone(),
            });
            process::exit(1);
        }
    };

    // Run compiler pipeline
    match compile(&source) {
        Ok(rust_code) => {
            if emit_rust {
                println!("{}", rust_code);
            }

            // Write to output file
            let out_path = output_path.unwrap_or_else(|| {
                source_path.replace(".ss", ".rs")
            });

            if let Err(e) = fs::write(&out_path, &rust_code) {
                eprintln!("Error writing output file: {}", e);
                process::exit(1);
            }

            eprintln!("✓ Compiled {} → {}", source_path, out_path);

            if run {
                // Compile and run via rustc
                let binary_path = out_path.replace(".rs", "");
                let rustc_status = process::Command::new("rustc")
                    .arg(&out_path)
                    .arg("-o")
                    .arg(&binary_path)
                    .status();

                match rustc_status {
                    Ok(status) if status.success() => {
                        eprintln!("✓ Rust compilation successful");
                        let run_status = process::Command::new(&binary_path)
                            .status();
                        match run_status {
                            Ok(s) => process::exit(s.code().unwrap_or(0)),
                            Err(e) => {
                                eprintln!("Error running binary: {}", e);
                                process::exit(1);
                            }
                        }
                    }
                    Ok(status) => {
                        eprintln!("Rust compilation failed with exit code: {:?}", status.code());
                        process::exit(1);
                    }
                    Err(e) => {
                        eprintln!("Failed to invoke rustc: {}", e);
                        eprintln!("Make sure rustc is installed and in your PATH");
                        process::exit(1);
                    }
                }
            }
        }
        Err(errors) => {
            for err in &errors {
                eprintln!("{}", err);
            }
            eprintln!("\n✗ Compilation failed with {} error(s)", errors.len());
            process::exit(1);
        }
    }
}

fn compile(source: &str) -> Result<String, Vec<SSError>> {
    // Phase 1: Lexing
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().map_err(|e| vec![e])?;

    // Phase 2: Parsing
    let mut parser = Parser::new(tokens);
    let program = parser.parse().map_err(|e| vec![e])?;

    // Phase 3: Semantic Analysis
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(&program)?;

    // Phase 4: Code Generation
    let mut codegen = CodeGen::new();
    let rust_code = codegen.generate(&program);

    Ok(rust_code)
}

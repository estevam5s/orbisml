pub mod lexer;
pub mod parser;
pub mod ast;
pub mod generator;

pub use lexer::{tokenize, Token, TokenType, LexerError};
pub use parser::{parse, ParserError};
pub use generator::{compile, Generator, Output};

use std::path::{Path, PathBuf};
use std::fs;

#[derive(Debug, Clone)]
pub struct CompileOptions {
    pub minify: bool,
    pub source_map: bool,
    pub target: CompileTarget,
    pub output_dir: PathBuf,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            minify: false,
            source_map: false,
            target: CompileTarget::Html,
            output_dir: PathBuf::from("dist"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum CompileTarget {
    Html,
    HtmlWithSsr,
    Ssg,
}

pub struct Compiler {
    options: CompileOptions,
}

impl Compiler {
    pub fn new(options: CompileOptions) -> Self {
        Self { options }
    }

    pub fn compile_file(&self, path: &Path) -> Result<Output, CompilerError> {
        let content = fs::read_to_string(path)
            .map_err(|e| CompilerError::IoError(e.to_string()))?;

        self.compile_string(&content, path)
    }

    pub fn compile_string(&self, content: &str, _source: &Path) -> Result<Output, CompilerError> {
        let ast = parser::parse(content).map_err(|e| CompilerError::ParseError(e.to_string()))?;
        
        eprintln!("AST: {:?}", ast);
        
        let mut generator = generator::Generator::new();
        let html = generator.generate_html(&ast);
        
        let output = Output {
            html,
            css: String::new(),
            js: String::new(),
            components: Vec::new(),
        };
        
        Ok(output)
    }

    pub fn compile_directory(&self, dir: &Path) -> Result<Vec<Output>, CompilerError> {
        let mut outputs = Vec::new();
        
        self.compile_directory_recursive(dir, &mut outputs)?;
        
        Ok(outputs)
    }
    
    fn compile_directory_recursive(&self, dir: &Path, outputs: &mut Vec<Output>) -> Result<(), CompilerError> {
        let entries = fs::read_dir(dir)
            .map_err(|e| CompilerError::IoError(e.to_string()))?;
        
        for entry in entries.flatten() {
            let path = entry.path();
            
            if path.is_dir() {
                self.compile_directory_recursive(&path, outputs)?;
            } else if path.extension().map_or(false, |ext| ext == "obm") {
                match self.compile_file(&path) {
                    Ok(output) => outputs.push(output),
                    Err(e) => {
                        eprintln!("Error compiling {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(())
    }

    pub fn build(&self, src_dir: &Path, dist_dir: &Path) -> Result<BuildResult, CompilerError> {
        fs::create_dir_all(dist_dir)
            .map_err(|e| CompilerError::IoError(e.to_string()))?;

        let outputs = self.compile_directory(src_dir)?;
        
        let mut files_written = 0;
        
        for output in &outputs {
            let filename = "index.html";
            let path = dist_dir.join(filename);
            
            let content = if self.options.minify {
                minify_html(&output.html)
            } else {
                output.html.clone()
            };
            
            fs::write(&path, content)
                .map_err(|e| CompilerError::IoError(e.to_string()))?;
            
            files_written += 1;
        }
        
        Ok(BuildResult {
            files_written,
            errors: Vec::new(),
        })
    }
}

fn minify_html(html: &str) -> String {
    let mut result = String::with_capacity(html.len());
    let mut in_tag = false;
    let mut in_content = true;
    let mut prev_char = ' ';
    
    for c in html.chars() {
        if c == '<' {
            in_tag = true;
            in_content = false;
            result.push(c);
        } else if c == '>' {
            in_tag = false;
            result.push(c);
        } else if in_tag {
            if c == '"' {
                result.push(c);
            } else if c == ' ' && prev_char == ' ' {
                // Skip extra spaces in tags
            } else {
                result.push(c);
            }
        } else {
            if c == '\n' || c == '\r' {
                if prev_char != '\n' && prev_char != '\r' {
                    result.push(' ');
                }
            } else if c == '\t' {
                result.push(' ');
            } else {
                result.push(c);
            }
        }
        
        prev_char = c;
    }
    
    result
}

#[derive(Debug, Clone)]
pub struct BuildResult {
    pub files_written: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum CompilerError {
    IoError(String),
    ParseError(String),
    ValidationError(String),
    GenerationError(String),
}

impl std::fmt::Display for CompilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError(msg) => write!(f, "IO Error: {}", msg),
            Self::ParseError(msg) => write!(f, "Parse Error: {}", msg),
            Self::ValidationError(msg) => write!(f, "Validation Error: {}", msg),
            Self::GenerationError(msg) => write!(f, "Generation Error: {}", msg),
        }
    }
}

impl std::error::Error for CompilerError {}

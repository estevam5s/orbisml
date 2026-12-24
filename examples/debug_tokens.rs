use crate::compiler::lexer::tokenize;

fn main() {
    let input = r#":title
    -> "Hello""#;
    
    match tokenize(input) {
        Ok(tokens) => {
            for token in tokens {
                println!("{:?}", token);
            }
        }
        Err(e) => {
            eprintln!("Error: {}", e);
        }
    }
}

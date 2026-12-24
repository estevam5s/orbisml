use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Elements
    ElementStart,
    ElementEnd,

    // Directives
    Directive,

    // Blocks
    StyleBlock,
    ScriptBlock,
    ServerBlock,
    GlobalStyle,

    // Operators
    Property,
    Attribute,
    EventHandler,
    Slot,
    SlotNamed,

    // Control flow
    Conditional,
    ConditionalElse,
    Loop,

    // Data
    Identifier,
    String,
    Number,
    Boolean,

    // Structure
    Indent,
    Dedent,
    Newline,
    EndOfFile,

    // Comments
    Comment,

    // Special
    Filter,
    Bind,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(
        token_type: TokenType,
        value: impl Into<String>,
        line: usize,
        column: usize,
    ) -> Self {
        Self {
            token_type,
            value: value.into(),
            line,
            column,
        }
    }
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
    indent_stack: Vec<usize>,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
            indent_stack: vec![0],
            tokens: Vec::new(),
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        while !self.is_at_end() {
            self.scan_token()?;
        }

        self.tokens
            .push(Token::new(TokenType::EndOfFile, "", self.line, self.column));

        Ok(std::mem::take(&mut self.tokens))
    }

    fn scan_token(&mut self) -> Result<(), LexerError> {
        let c = self.peek();

        match c {
            '\n' => {
                self.advance();
                self.tokens.push(Token::new(
                    TokenType::Newline,
                    "\\n",
                    self.line,
                    self.column,
                ));
                self.line += 1;
                self.column = 1;
            }
            ' ' | '\t' => {
                self.skip_whitespace();
            }
            '/' if self.peek_next() == '/' => {
                self.comment_line();
            }
            '/' if self.peek_next() == '*' => {
                self.comment_block();
            }
            '"' | '\'' => {
                self.string()?;
            }
            '#' => {
                self.advance();
                if self.match_char('s')
                    && self.peek() == 't'
                    && self.peek_next() == 'y'
                    && self.peek_nth(3) == 'l'
                    && self.peek_nth(4) == 'e'
                {
                    self.advance_n(4);
                    self.tokens.push(Token::new(
                        TokenType::StyleBlock,
                        "#style",
                        self.line,
                        self.column - 5,
                    ));
                } else {
                    return Err(LexerError::UnexpectedCharacter('#', self.line, self.column));
                }
            }
            ':' => {
                self.advance();
                // Check for :: (slot)
                if self.peek() == ':' {
                    self.advance();
                    if self.is_alpha(self.peek()) || self.peek() == '_' {
                        let name = self.word()?;
                        self.tokens.push(Token::new(
                            TokenType::SlotNamed,
                            name,
                            self.line,
                            self.column,
                        ));
                    } else {
                        self.tokens
                            .push(Token::new(TokenType::Slot, "::", self.line, self.column));
                    }
                } else if self.peek() == 's'
                    && self.peek_next() == 't'
                    && self.peek_nth(2) == 'y'
                    && self.peek_nth(3) == 'l'
                    && self.peek_nth(4) == 'e'
                {
                    self.advance_n(4);
                    self.tokens.push(Token::new(
                        TokenType::StyleBlock,
                        "#style",
                        self.line,
                        self.column - 5,
                    ));
                } else if self.is_alpha(self.peek()) || self.peek() == '_' {
                    let word = self.word()?;
                    self.tokens.push(Token::new(
                        TokenType::ElementStart,
                        word,
                        self.line,
                        self.column,
                    ));
                } else {
                    return Err(LexerError::UnexpectedCharacter(':', self.line, self.column));
                }
            }
            '$' => {
                self.advance();
                let word = self.word()?;
                match word.as_str() {
                    "script" => self.tokens.push(Token::new(
                        TokenType::ScriptBlock,
                        "$script",
                        self.line,
                        self.column - 6,
                    )),
                    "server" => self.tokens.push(Token::new(
                        TokenType::ServerBlock,
                        "$server",
                        self.line,
                        self.column - 6,
                    )),
                    "const" | "export" => {
                        self.tokens.push(Token::new(
                            TokenType::Identifier,
                            word,
                            self.line,
                            self.column,
                        ));
                    }
                    _ => {
                        self.tokens.push(Token::new(
                            TokenType::Identifier,
                            word,
                            self.line,
                            self.column,
                        ));
                    }
                }
            }
            '@' => {
                self.advance();
                let word = self.word()?;
                self.tokens.push(Token::new(
                    TokenType::Directive,
                    word,
                    self.line,
                    self.column,
                ));
            }
            '?' => {
                self.advance();
                let word = self.word()?;
                match word.as_str() {
                    "if" => self.tokens.push(Token::new(
                        TokenType::Conditional,
                        "?if",
                        self.line,
                        self.column - 2,
                    )),
                    "else" => self.tokens.push(Token::new(
                        TokenType::ConditionalElse,
                        "?else",
                        self.line,
                        self.column - 4,
                    )),
                    "unless" => self.tokens.push(Token::new(
                        TokenType::Conditional,
                        "?unless",
                        self.line,
                        self.column - 6,
                    )),
                    _ => {
                        return Err(LexerError::UnknownDirective(word, self.line, self.column));
                    }
                }
            }
            '~' => {
                self.advance();
                let word = self.word()?;
                match word.as_str() {
                    "each" => self.tokens.push(Token::new(
                        TokenType::Loop,
                        "~each",
                        self.line,
                        self.column - 4,
                    )),
                    "range" => self.tokens.push(Token::new(
                        TokenType::Loop,
                        "~range",
                        self.line,
                        self.column - 5,
                    )),
                    "while" => self.tokens.push(Token::new(
                        TokenType::Loop,
                        "~while",
                        self.line,
                        self.column - 5,
                    )),
                    _ => {
                        return Err(LexerError::UnknownLoop(word, self.line, self.column));
                    }
                }
            }
            '-' => {
                self.advance();
                if self.peek() == '>' {
                    self.advance();
                    self.tokens.push(Token::new(
                        TokenType::Property,
                        "->",
                        self.line,
                        self.column - 1,
                    ));
                } else if self.peek() == '-' {
                    self.advance();
                    self.tokens.push(Token::new(
                        TokenType::Attribute,
                        "--",
                        self.line,
                        self.column - 1,
                    ));
                } else if self.peek().is_ascii_digit() {
                    self.number()?;
                } else {
                    return Err(LexerError::UnexpectedCharacter('-', self.line, self.column));
                }
            }
            '=' => {
                self.advance();
                if self.peek() == '>' {
                    self.advance();
                    self.tokens.push(Token::new(
                        TokenType::EventHandler,
                        "=>",
                        self.line,
                        self.column - 1,
                    ));
                } else {
                    self.tokens.push(Token::new(
                        TokenType::Attribute,
                        "=",
                        self.line,
                        self.column,
                    ));
                }
            }
            '{' | '}' => {
                self.advance();
                self.tokens.push(Token::new(
                    TokenType::Filter,
                    c.to_string(),
                    self.line,
                    self.column,
                ));
            }
            _ if c.is_ascii_digit() => {
                self.number()?;
            }
            _ if self.is_alpha(c) || c == '_' => {
                let word = self.word()?;
                match word.as_str() {
                    "true" | "false" => {
                        self.tokens.push(Token::new(
                            TokenType::Boolean,
                            word,
                            self.line,
                            self.column,
                        ));
                    }
                    "null" | "undefined" | "self" | "event" | "children" => {
                        self.tokens.push(Token::new(
                            TokenType::Identifier,
                            word,
                            self.line,
                            self.column,
                        ));
                    }
                    _ => {
                        self.tokens.push(Token::new(
                            TokenType::Identifier,
                            word,
                            self.line,
                            self.column,
                        ));
                    }
                }
            }
            _ => {
                self.advance();
            }
        }

        Ok(())
    }

    fn skip_whitespace(&mut self) -> Result<(), LexerError> {
        let start_col = self.column;

        while self.peek() == ' ' || self.peek() == '\t' {
            self.advance();
        }

        let whitespace = self.column - start_col;

        if !self.is_at_end() && !self.peek().is_whitespace() {
            if whitespace > *self.indent_stack.last().unwrap() {
                self.indent_stack.push(whitespace);
                self.tokens.push(Token::new(
                    TokenType::Indent,
                    "INDENT",
                    self.line,
                    self.column,
                ));
            } else if whitespace < *self.indent_stack.last().unwrap() {
                while let Some(&last) = self.indent_stack.last() {
                    if whitespace < last {
                        self.indent_stack.pop();
                        self.tokens.push(Token::new(
                            TokenType::Dedent,
                            "DEDENT",
                            self.line,
                            self.column,
                        ));
                    } else {
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    fn comment_line(&mut self) {
        while self.peek() != '\n' && !self.is_at_end() {
            self.advance();
        }
    }

    fn comment_block(&mut self) {
        self.advance_n(2);
        while !self.is_at_end() {
            if self.peek() == '*' && self.peek_next() == '/' {
                self.advance_n(2);
                break;
            }
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }
    }

    fn string(&mut self) -> Result<(), LexerError> {
        let quote = self.peek();
        self.advance();

        let mut value = String::new();

        while self.peek() != quote && !self.is_at_end() {
            if self.peek() == '\\' {
                self.advance();
                match self.peek() {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    'r' => value.push('\r'),
                    '\\' => value.push('\\'),
                    '\'' => value.push('\''),
                    '"' => value.push('"'),
                    c => value.push(c),
                }
            } else if self.peek() == '\n' {
                return Err(LexerError::UnterminatedString(self.line, self.column));
            } else {
                value.push(self.peek());
            }
            self.advance();
        }

        if self.is_at_end() {
            return Err(LexerError::UnterminatedString(self.line, self.column));
        }

        self.advance();
        self.tokens
            .push(Token::new(TokenType::String, value, self.line, self.column));

        Ok(())
    }

    fn number(&mut self) -> Result<(), LexerError> {
        let mut value = String::new();

        while self.peek().is_ascii_digit() || self.peek() == '.' {
            value.push(self.peek());
            self.advance();
        }

        self.tokens
            .push(Token::new(TokenType::Number, value, self.line, self.column));

        Ok(())
    }

    fn word(&mut self) -> Result<String, LexerError> {
        let mut word = String::new();

        while self.is_alphanumeric(self.peek()) || self.peek() == '_' || self.peek() == '-' {
            word.push(self.peek());
            self.advance();
        }

        Ok(word)
    }

    fn is_alpha(&self, c: char) -> bool {
        c.is_ascii_alphabetic() || c == '_'
    }

    fn is_alphanumeric(&self, c: char) -> bool {
        c.is_ascii_alphanumeric() || c == '_'
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.input.len()
    }

    fn peek(&self) -> char {
        self.input.get(self.position).copied().unwrap_or('\0')
    }

    fn peek_next(&self) -> char {
        self.input.get(self.position + 1).copied().unwrap_or('\0')
    }

    fn peek_nth(&self, n: usize) -> char {
        self.input.get(self.position + n).copied().unwrap_or('\0')
    }

    fn advance(&mut self) -> char {
        let c = self.peek();
        self.position += 1;
        self.column += 1;
        c
    }

    fn advance_n(&mut self, n: usize) {
        for _ in 0..n {
            self.advance();
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.peek() != expected {
            false
        } else {
            self.advance();
            true
        }
    }
}

#[derive(Debug, Clone)]
pub enum LexerError {
    UnexpectedCharacter(char, usize, usize),
    UnterminatedString(usize, usize),
    UnknownDirective(String, usize, usize),
    UnknownLoop(String, usize, usize),
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedCharacter(c, line, col) => {
                write!(
                    f,
                    "Unexpected character '{}' at line {}, column {}",
                    c, line, col
                )
            }
            Self::UnterminatedString(line, col) => {
                write!(f, "Unterminated string at line {}, column {}", line, col)
            }
            Self::UnknownDirective(name, line, col) => {
                write!(
                    f,
                    "Unknown directive '{}' at line {}, column {}",
                    name, line, col
                )
            }
            Self::UnknownLoop(name, line, col) => {
                write!(
                    f,
                    "Unknown loop '{}' at line {}, column {}",
                    name, line, col
                )
            }
        }
    }
}

impl std::error::Error for LexerError {}

pub fn tokenize(input: &str) -> Result<Vec<Token>, LexerError> {
    let mut lexer = Lexer::new(input);
    lexer.tokenize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_element() {
        let input = ":div\n    :p -> \"Hello\"";
        let tokens = tokenize(input).unwrap();

        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::ElementStart && t.value == "div"));
        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::ElementStart && t.value == "p"));
        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::Property && t.value == "->"));
    }

    #[test]
    fn test_directive() {
        let input = "@page index\n    :html";
        let tokens = tokenize(input).unwrap();

        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::Directive && t.value == "page"));
    }

    #[test]
    fn test_conditional() {
        let input = "?if user.loggedIn\n    :p -> \"Hello\"";
        let tokens = tokenize(input).unwrap();

        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::Conditional && t.value == "?if"));
    }

    #[test]
    fn test_loop() {
        let input = "~each items as item\n    :li -> item.name";
        let tokens = tokenize(input).unwrap();

        assert!(tokens
            .iter()
            .any(|t| t.token_type == TokenType::Loop && t.value == "~each"));
    }

    #[test]
    fn test_style_block() {
        let input = "#style\n    .class\n        color: red";
        let tokens = tokenize(input).unwrap();

        assert!(tokens.iter().any(|t| t.token_type == TokenType::StyleBlock));
    }
}

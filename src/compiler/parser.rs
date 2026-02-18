use crate::compiler::ast::*;
use crate::compiler::lexer::{tokenize, Token, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<AST, ParserError> {
        let mut ast = AST::new();

        while !self.is_at_end() {
            self.skip_newlines();

            if self.is_at_end() {
                break;
            }

            match self.peek().token_type {
                TokenType::Directive => {
                    let node = self.directive()?;
                    ast.add_node(node);
                }
                TokenType::StyleBlock => {
                    ast.global_styles = Some(Box::new(self.style_block()?));
                }
                TokenType::Comment => {
                    self.advance();
                }
                TokenType::ElementStart => {
                    let elem = self.element()?;
                    ast.add_node(elem);
                }
                _ => {
                    self.advance();
                }
            }
        }

        Ok(ast)
    }

    fn directive(&mut self) -> Result<Node, ParserError> {
        let directive_token = self.advance();
        let name = directive_token.value.clone();

        match name.as_str() {
            "page" => self.parse_page(),
            "component" => self.parse_component(),
            "use" | "import" => self.parse_import(),
            "layout" => self.parse_layout(),
            _ => Err(ParserError::UnknownDirective(name)),
        }
    }

    fn parse_page(&mut self) -> Result<Node, ParserError> {
        let name = if self.check(TokenType::Identifier) {
            self.advance().value.clone()
        } else {
            "index".to_string()
        };

        self.consume_newline()?;

        let mut children = Vec::new();
        let mut style = None;
        let mut html_element: Option<Box<ElementNode>> = None;
        let mut body_processed = false;

        while !self.is_at_end() {
            self.skip_newlines();

            if self.check(TokenType::Directive) || self.is_at_end() {
                break;
            }

            if self.check(TokenType::StyleBlock) {
                style = Some(Box::new(self.style_block()?));
                continue;
            }

            if self.check(TokenType::ElementStart) {
                let element_node = self.element()?;

                if let Node::Element(elem) = element_node {
                    if elem.tag == "html" || elem.tag == "body" {
                        // If this is an html or body element, collect ALL subsequent elements as its children
                        let mut container_elem = elem;

                        // Keep collecting elements until we run out or hit a directive
                        while !self.is_at_end() {
                            self.skip_newlines();

                            if self.check(TokenType::Directive) || self.is_at_end() {
                                break;
                            }

                            if self.check(TokenType::StyleBlock) {
                                style = Some(Box::new(self.style_block()?));
                                continue;
                            }

                            if self.check(TokenType::ElementStart) {
                                let child = self.element()?;
                                if let Node::Element(e) = child {
                                    container_elem.children.push(Node::Element(e));
                                }
                            } else {
                                break;
                            }
                        }

                        if container_elem.tag == "html" {
                            html_element = Some(Box::new(container_elem));
                        } else {
                            // For body, mark as processed and add to html
                            body_processed = true;
                            if let Some(ref mut html) = html_element {
                                html.children.push(Node::Element(container_elem));
                            } else {
                                children.push(Node::Element(container_elem));
                            }
                        }
                    } else {
                        // Non-html/body elements: add to body if processed, else to html, else as-is
                        if body_processed {
                            if let Some(ref mut html) = html_element {
                                // Find body and add to it
                                for child in html.children.iter_mut() {
                                    if let Node::Element(ref mut e) = child {
                                        if e.tag == "body" {
                                            e.children.push(Node::Element(elem));
                                            break;
                                        }
                                    }
                                }
                            } else {
                                children.push(Node::Element(elem));
                            }
                        } else if let Some(ref mut html) = html_element {
                            html.children.push(Node::Element(elem));
                        } else {
                            children.push(Node::Element(elem));
                        }
                    }
                }
            } else {
                self.advance();
            }
        }

        // If we have an html element, use it as the only child
        if let Some(html) = html_element {
            children = vec![Node::Element(*html)];
        }

        Ok(Node::Page(PageNode {
            name,
            props: vec![],
            children,
            style,
            script: None,
            components: vec![],
            layout: None,
        }))
    }

    fn parse_component(&mut self) -> Result<Node, ParserError> {
        let name = self.expect_identifier("component name")?;

        let mut props = Vec::new();

        // Check for props (e.g., "-> title: String")
        while self.check(TokenType::Property) {
            self.advance(); // consume ->

            let prop_name = self.expect_identifier("prop name")?;

            // Skip the colon
            if self.check(TokenType::Attribute) && self.peek().value == ":" {
                self.advance();
            }

            // Get the type
            let prop_type = if self.check(TokenType::Identifier) {
                let type_str = self.advance().value.to_lowercase();
                match type_str.as_str() {
                    "string" => PropType::String,
                    "number" => PropType::Number,
                    "boolean" => PropType::Boolean,
                    "array" => PropType::Array,
                    "object" => PropType::Object,
                    "function" => PropType::Function,
                    _ => PropType::Any,
                }
            } else {
                PropType::Any
            };

            self.consume_newline()?;

            props.push(PropDefinition {
                name: prop_name,
                prop_type,
                optional: false,
                default: None,
            });
        }

        self.consume_newline()?;

        let mut children = Vec::new();
        let mut style = None;

        while !self.is_at_end() {
            self.skip_newlines();

            if self.check(TokenType::Directive) || self.is_at_end() {
                break;
            }

            if self.check(TokenType::StyleBlock) {
                style = Some(Box::new(self.style_block()?));
                continue;
            }

            if self.check(TokenType::ElementStart) {
                children.push(self.element()?);
            } else {
                self.advance();
            }
        }

        Ok(Node::Component(ComponentNode {
            name,
            props,
            children,
            style,
            script: None,
            slots: vec![],
            extends: None,
        }))
    }

    fn element(&mut self) -> Result<Node, ParserError> {
        let tag_token = self.advance();
        let tag = tag_token.value.clone();
        let element_col = tag_token.column;

        let mut attributes = Vec::new();

        while !self.is_at_end() {
            if self.check(TokenType::Newline)
                || self.check(TokenType::Property)
                || self.check(TokenType::String)
                || self.check(TokenType::Indent)
                || self.check(TokenType::ElementStart)
                || self.check(TokenType::Directive)
                || self.check(TokenType::Conditional)
                || self.check(TokenType::Loop)
                || self.check(TokenType::Slot)
                || self.check(TokenType::SlotNamed)
                || self.check(TokenType::Dedent)
            {
                break;
            }

            if self.check(TokenType::Attribute) {
                let attr_name = self.advance().value.clone();

                if self.check(TokenType::Attribute) && self.peek().value == "=" {
                    self.advance();
                    let value = self.parse_attribute_value()?;
                    attributes.push(AttributeNode {
                        name: attr_name,
                        value,
                    });
                } else {
                    attributes.push(AttributeNode {
                        name: attr_name,
                        value: AttributeValue::Boolean(true),
                    });
                }
            } else {
                self.advance();
            }
        }

        let mut children = Vec::new();
        let mut has_inline_text = false;

        // Skip dedents to find content
        while self.check(TokenType::Dedent)
            || self.check(TokenType::Indent)
            || self.check(TokenType::Newline)
        {
            self.advance();
        }

        if self.check(TokenType::String) {
            let content = self.advance().value.clone();
            children.push(Node::Text(TextNode { value: content }));
            has_inline_text = true;
        } else if self.check(TokenType::Property) {
            self.advance();
            while self.check(TokenType::Dedent)
                || self.check(TokenType::Indent)
                || self.check(TokenType::Newline)
            {
                self.advance();
            }
            if self.check(TokenType::String) || self.check(TokenType::Identifier) {
                let content = self.advance().value.clone();
                children.push(Node::Text(TextNode { value: content }));
                has_inline_text = true;
            }
        }

        self.consume_newline();

        // Only accept children if no inline text content - use Indent/Dedent tokens
        if !has_inline_text {
            // Collect children that are more indented than current element
            while !self.is_at_end() {
                // If we see a Dedent, stop (means we're going back up)
                if self.check(TokenType::Dedent) {
                    self.advance();
                    continue;
                }

                // Skip newlines and indents at the start
                while self.check(TokenType::Newline) || self.check(TokenType::Indent) {
                    self.advance();
                }

                if self.is_at_end() || self.check(TokenType::Dedent) {
                    break;
                }

                if self.check(TokenType::ElementStart) {
                    children.push(self.element()?);
                } else if self.check(TokenType::Conditional) {
                    children.push(self.conditional()?);
                } else if self.check(TokenType::Loop) {
                    children.push(self.loop_node()?);
                } else {
                    break;
                }
            }
        }

        Ok(Node::Element(ElementNode {
            tag,
            attributes,
            children,
            events: vec![],
            id: None,
            classes: vec![],
        }))
    }

    fn conditional(&mut self) -> Result<Node, ParserError> {
        let kind = if self.peek().value.starts_with("?if") {
            ConditionalKind::If
        } else if self.peek().value.starts_with("?unless") {
            ConditionalKind::Unless
        } else {
            return Err(ParserError::UnexpectedToken("conditional"));
        };

        self.advance();

        let condition = if self.check(TokenType::Identifier) || self.check(TokenType::String) {
            self.advance().value.clone()
        } else {
            String::new()
        };

        self.consume_newline()?;

        let mut consequent = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                if self.check(TokenType::ElementStart) {
                    consequent.push(self.element()?);
                } else {
                    self.advance();
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(Node::Conditional(ConditionalNode {
            condition,
            kind,
            consequent,
            alternate: None,
        }))
    }

    fn loop_node(&mut self) -> Result<Node, ParserError> {
        let kind = match self.peek().value.as_str() {
            "~each" => LoopKind::Each,
            "~range" => LoopKind::Range,
            "~while" => LoopKind::While,
            _ => return Err(ParserError::UnexpectedToken("loop")),
        };

        self.advance();

        let iterable = if self.check(TokenType::Identifier) {
            self.advance().value.clone()
        } else {
            String::new()
        };

        let iterator = if self.check(TokenType::Identifier) && self.peek().value == "as" {
            self.advance();
            self.expect_identifier("iterator")?
        } else {
            "item".to_string()
        };

        self.consume_newline()?;

        let mut body = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                if self.check(TokenType::ElementStart) {
                    body.push(self.element()?);
                } else {
                    self.advance();
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(Node::Loop(LoopNode {
            iterator,
            iterable,
            kind,
            body,
        }))
    }

    fn slot(&mut self) -> Result<Node, ParserError> {
        let name = if self.check(TokenType::SlotNamed) {
            let n = self.advance().value.clone();
            Some(n)
        } else {
            self.advance();
            None
        };

        self.consume_newline()?;

        let mut children = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                if self.check(TokenType::ElementStart) {
                    children.push(self.element()?);
                } else {
                    self.advance();
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(Node::Slot(SlotNode { name, children }))
    }

    fn style_block(&mut self) -> Result<Node, ParserError> {
        self.advance();

        self.consume_newline()?;

        let mut rules = Vec::new();
        let mut root_variables = Vec::new();

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                if self.peek().value == ":root" {
                    self.advance();
                    root_variables = self.parse_css_variables()?;
                } else if self.check(TokenType::Identifier)
                    || self.peek().value.starts_with('.')
                    || self.peek().value.starts_with('#')
                {
                    rules.push(self.parse_style_rule()?);
                } else {
                    self.advance();
                }
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(Node::StyleBlock(StyleBlockNode {
            rules,
            mixins: vec![],
            root_variables,
            media_queries: vec![],
        }))
    }

    fn parse_css_variables(&mut self) -> Result<Vec<StyleVariable>, ParserError> {
        let mut vars = Vec::new();

        self.consume_newline()?;

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                let name = self.advance().value.clone();
                self.advance();
                let value = self.advance().value.clone();

                vars.push(StyleVariable {
                    name: format!("--{}", name),
                    value,
                });

                self.consume_newline()?;
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(vars)
    }

    fn parse_style_rule(&mut self) -> Result<StyleRule, ParserError> {
        let selector = self.advance().value.clone();
        let mut properties = std::collections::HashMap::new();
        let mut nested = Vec::new();

        self.consume_newline()?;

        if self.check(TokenType::Indent) {
            self.advance();

            while !self.check(TokenType::Dedent) && !self.is_at_end() {
                self.skip_newlines();

                if self.check(TokenType::Dedent) || self.is_at_end() {
                    break;
                }

                if self.peek().value.starts_with('.')
                    || self.peek().value.starts_with('#')
                    || self.peek().value.starts_with(':')
                    || self.peek().value == "&"
                {
                    nested.push(self.parse_style_rule()?);
                } else if self.check(TokenType::Identifier) {
                    let prop_name = self.advance().value.clone();
                    self.advance();
                    let prop_value = self.advance().value.clone();
                    properties.insert(prop_name, prop_value);
                } else {
                    self.advance();
                }

                self.consume_newline()?;
            }

            if self.check(TokenType::Dedent) {
                self.advance();
            }
        }

        Ok(StyleRule {
            selector,
            properties,
            nested,
            pseudo_classes: vec![],
            parent_selector: None,
        })
    }

    fn parse_import(&mut self) -> Result<Node, ParserError> {
        let path = if self.check(TokenType::String) {
            self.advance().value.clone()
        } else {
            self.expect_identifier("import path")?
        };

        Ok(Node::Import(ImportNode {
            path,
            alias: None,
            module: None,
        }))
    }

    fn parse_layout(&mut self) -> Result<Node, ParserError> {
        let name = self.expect_identifier("layout name")?;

        Ok(Node::Directive(DirectiveNode {
            name: "layout".to_string(),
            value: Some(name),
            children: vec![],
        }))
    }

    fn parse_attribute_value(&mut self) -> Result<AttributeValue, ParserError> {
        if self.check(TokenType::String) {
            let val = self.advance().value.clone();
            Ok(AttributeValue::String(val))
        } else if self.check(TokenType::Number) {
            let val = self.advance().value.parse::<f64>().unwrap_or(0.0);
            Ok(AttributeValue::Number(val))
        } else if self.check(TokenType::Boolean) {
            let val = self.advance().value == "true";
            Ok(AttributeValue::Boolean(val))
        } else if self.check(TokenType::Identifier) {
            let val = self.advance().value.clone();
            if val.starts_with('{') && val.ends_with('}') {
                Ok(AttributeValue::Expression(
                    val[1..val.len() - 1].to_string(),
                ))
            } else {
                Ok(AttributeValue::String(val))
            }
        } else {
            Ok(AttributeValue::None)
        }
    }

    fn expect_identifier(&mut self, context: &str) -> Result<String, ParserError> {
        if self.check(TokenType::Identifier) {
            Ok(self.advance().value.clone())
        } else {
            Err(ParserError::ExpectedIdentifier(context.to_string()))
        }
    }

    fn consume_newline(&mut self) -> Result<(), ParserError> {
        if self.check(TokenType::Newline) {
            self.advance();
        }
        Ok(())
    }

    fn skip_newlines(&mut self) {
        while self.check(TokenType::Newline) {
            self.advance();
        }
    }

    fn peek(&self) -> Token {
        self.tokens
            .get(self.current)
            .cloned()
            .unwrap_or(Token::new(TokenType::EndOfFile, "", 0, 0))
    }

    fn check(&self, token_type: TokenType) -> bool {
        !self.is_at_end() && self.peek().token_type == token_type
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.tokens
            .get(self.current - 1)
            .cloned()
            .unwrap_or(Token::new(TokenType::EndOfFile, "", 0, 0))
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len() || self.peek().token_type == TokenType::EndOfFile
    }
}

#[derive(Debug, Clone)]
pub enum ParserError {
    UnexpectedToken(&'static str),
    UnknownDirective(String),
    ExpectedIdentifier(String),
    UnexpectedEndOfFile,
    InvalidSyntax(String),
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedToken(tok) => write!(f, "Unexpected token: {}", tok),
            Self::UnknownDirective(dir) => write!(f, "Unknown directive: {}", dir),
            Self::ExpectedIdentifier(ctx) => write!(f, "Expected identifier for {}", ctx),
            Self::UnexpectedEndOfFile => write!(f, "Unexpected end of file"),
            Self::InvalidSyntax(msg) => write!(f, "Invalid syntax: {}", msg),
        }
    }
}

impl std::error::Error for ParserError {}

pub fn parse(input: &str) -> Result<AST, ParserError> {
    let tokens = tokenize(input).map_err(|e| ParserError::InvalidSyntax(e.to_string()))?;
    let mut parser = Parser::new(tokens);
    parser.parse()
}

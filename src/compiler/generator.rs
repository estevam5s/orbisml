use crate::compiler::ast::*;

pub struct Generator {
    indent_level: usize,
}

impl Generator {
    pub fn new() -> Self {
        Self {
            indent_level: 0,
        }
    }

    pub fn generate_html(&mut self, ast: &AST) -> String {
        let mut html = String::new();
        
        // Generate global styles
        if let Some(style) = &ast.global_styles {
            let css = self.generate_css(style);
            html.push_str(&format!("<style>{}</style>\n", css));
        }

        // Generate each page
        for node in &ast.pages {
            html.push_str(&self.generate_node(node));
            html.push('\n');
        }

        html
    }

    fn generate_node(&mut self, node: &Node) -> String {
        match node {
            Node::Page(page) => self.generate_page(page),
            Node::Component(comp) => self.generate_component(comp),
            Node::Element(elem) => self.generate_element(elem),
            Node::Text(text) => self.escape_html(&text.value),
            Node::Expression(expr) => self.generate_expression(expr),
            Node::Conditional(cond) => self.generate_conditional(cond),
            Node::Loop(loop_node) => self.generate_loop(loop_node),
            Node::Slot(slot) => self.generate_slot(slot),
            Node::StyleBlock(style) => self.generate_css(&Node::StyleBlock(style.clone())),
            Node::ScriptBlock(script) => self.generate_js(&script.statements),
            _ => String::new(),
        }
    }

    fn generate_page(&mut self, page: &PageNode) -> String {
        let mut html = String::new();
        
        // Check if already has html element in children
        let has_html = page.children.iter().any(|c| {
            if let Node::Element(e) = c {
                e.tag == "html"
            } else {
                false
            }
        });
        
        if has_html {
            // Use the html element from children
            for child in &page.children {
                html.push_str(&self.generate_node(child));
            }
        } else {
            // Generate standard HTML structure
            html.push_str("<!DOCTYPE html>\n");
            html.push_str("<html>\n<head>\n");
            html.push_str("  <meta charset=\"utf-8\">\n");
            html.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n");
            
            // Generate inline styles
            if let Some(style) = &page.style {
                let css = self.generate_css(style);
                html.push_str(&format!("  <style>{}</style>\n", css));
            }
            
            html.push_str("</head>\n<body>\n");
            
            // Generate page content with proper indentation
            self.indent_level = 2;
            for child in &page.children {
                html.push_str(&self.generate_node(child));
            }
            self.indent_level = 0;
            
            // Generate inline scripts
            if let Some(script) = &page.script {
                let js = self.generate_script_block(script);
                html.push_str(&format!("  <script>{}</script>\n", js));
            }
            
            html.push_str("</body>\n</html>");
        }
        
        html
    }

    fn generate_component(&mut self, comp: &ComponentNode) -> String {
        let mut html = String::new();
        
        html.push_str(&format!("<!-- Component: {} -->\n", comp.name));
        
        for child in &comp.children {
            html.push_str(&self.generate_node(child));
        }
        
        if let Some(style) = &comp.style {
            let css = self.generate_css(style);
            html.push_str(&format!("<style data-component=\"{}\">{}</style>\n", comp.name, css));
        }
        
        html
    }

    fn generate_element(&mut self, elem: &ElementNode) -> String {
        let mut html = String::new();
        
        // Add indentation
        for _ in 0..self.indent_level {
            html.push_str("  ");
        }
        
        html.push_str("<");
        html.push_str(&elem.tag);
        
        // Generate attributes
        for attr in &elem.attributes {
            html.push_str(&format!(" {}=\"{}\"", attr.name, self.attr_value_to_string(&attr.value)));
        }
        
        // Generate children
        if elem.children.is_empty() {
            // Self-closing for void elements
            let void_elements = ["meta", "link", "br", "hr", "img", "input", "area", "base", "col", "embed", "source", "track", "wbr"];
            if void_elements.contains(&elem.tag.as_str()) {
                html.push_str(" />\n");
            } else {
                html.push_str("></");
                html.push_str(&elem.tag);
                html.push_str(">\n");
            }
        } else {
            html.push_str(">\n");
            
            // Increase indent for children
            self.indent_level += 1;
            for child in &elem.children {
                html.push_str(&self.generate_node(child));
            }
            self.indent_level -= 1;
            
            // Add closing tag with indentation
            for _ in 0..self.indent_level {
                html.push_str("  ");
            }
            html.push_str("</");
            html.push_str(&elem.tag);
            html.push_str(">\n");
        }
        
        html
    }

    fn generate_conditional(&mut self, cond: &ConditionalNode) -> String {
        let mut html = String::new();
        
        for _ in 0..self.indent_level {
            html.push_str("  ");
        }
        
        match cond.kind {
            ConditionalKind::If => {
                html.push_str(&format!("{{{{#if {}}}}} ", cond.condition));
            }
            ConditionalKind::Unless => {
                html.push_str(&format!("{{{{#unless {}}}}} ", cond.condition));
            }
            ConditionalKind::Else => {
                html.push_str("{{else}}");
                return html;
            }
        }
        
        self.indent_level += 1;
        for child in &cond.consequent {
            html.push_str(&self.generate_node(child));
        }
        self.indent_level -= 1;
        
        if let Some(alternate) = &cond.alternate {
            html.push_str("{{else}}");
            self.indent_level += 1;
            for child in alternate {
                html.push_str(&self.generate_node(child));
            }
            self.indent_level -= 1;
        }
        
        html.push_str(&format!("{{{{/{} }}}}", match cond.kind {
            ConditionalKind::If => "if",
            ConditionalKind::Unless => "unless",
            ConditionalKind::Else => "if",
        }));
        
        html
    }

    fn generate_loop(&mut self, loop_node: &LoopNode) -> String {
        let mut html = String::new();
        
        for _ in 0..self.indent_level {
            html.push_str("  ");
        }
        
        let keyword = match loop_node.kind {
            LoopKind::Each => "each",
            LoopKind::Range => "each",
            LoopKind::While => "while",
        };
        
        html.push_str(&format!("{{{{#{keyword} {}}}}} ", loop_node.iterable));
        
        self.indent_level += 1;
        for child in &loop_node.body {
            html.push_str(&self.generate_node(child));
        }
        self.indent_level -= 1;
        
        html.push_str(&format!("{{{{/{}}}}} ", keyword));
        
        html
    }

    fn generate_slot(&mut self, slot: &SlotNode) -> String {
        if let Some(name) = &slot.name {
            format!("<slot name=\"{}\"></slot>", name)
        } else {
            "<slot></slot>".to_string()
        }
    }

    fn generate_expression(&mut self, expr: &ExpressionNode) -> String {
        match expr.kind {
            ExpressionKind::Interpolation => {
                format!("{{{{{}}}}}", expr.expression)
            }
            ExpressionKind::Binding => {
                format!("{{{{{} }}}}", expr.expression)
            }
            ExpressionKind::Property => {
                format!("{{{{{}}}}}", expr.expression)
            }
        }
    }

    fn escape_html(&self, s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    fn attr_value_to_string(&self, value: &AttributeValue) -> String {
        match value {
            AttributeValue::String(s) => s.clone(),
            AttributeValue::Number(n) => n.to_string(),
            AttributeValue::Boolean(b) => b.to_string(),
            AttributeValue::Expression(e) => format!("{{{{{}}}}}", e),
            AttributeValue::None => String::new(),
        }
    }

    pub fn generate_css(&mut self, style: &Node) -> String {
        match style {
            Node::StyleBlock(block) => {
                let mut css = String::new();
                
                // Generate CSS variables
                for var in &block.root_variables {
                    css.push_str(&format!("  {}: {};\n", var.name, var.value));
                }
                
                // Generate rules
                for rule in &block.rules {
                    css.push_str(&self.generate_css_rule(rule, 1));
                }
                
                css
            }
            _ => String::new(),
        }
    }

    fn generate_css_rule(&self, rule: &StyleRule, depth: usize) -> String {
        let indent = "  ".repeat(depth);
        let mut css = format!("{}{{\n", indent);
        
        // Generate properties
        for (prop, value) in &rule.properties {
            css.push_str(&format!("{}  {}: {};\n", indent, prop, value));
        }
        
        // Generate nested rules
        for nested in &rule.nested {
            let nested_selector = if nested.selector.starts_with('&') {
                nested.selector.replace('&', &rule.selector)
            } else if nested.selector.starts_with(':') || nested.selector.starts_with('.') {
                format!("{}{}", rule.selector, nested.selector)
            } else {
                format!("{} {}", rule.selector, nested.selector)
            };
            
            let mut new_rule = nested.clone();
            new_rule.selector = nested_selector;
            css.push_str(&self.generate_css_rule(&new_rule, depth + 1));
        }
        
        css.push_str(&format!("{}}}\n", indent));
        
        css
    }

    pub fn generate_js(&self, statements: &[ScriptStatement]) -> String {
        let mut js = String::new();
        
        for stmt in statements {
            js.push_str(&self.statement_to_js(stmt));
            js.push('\n');
        }
        
        js
    }

    fn statement_to_js(&self, stmt: &ScriptStatement) -> String {
        match stmt {
            ScriptStatement::VariableDeclaration(name, value) => {
                format!("const {} = {};", name, value)
            }
            ScriptStatement::FunctionDeclaration(name, body) => {
                format!("function {} {{ {} }}", name, body)
            }
            ScriptStatement::Import(path, alias) => {
                if let Some(a) = alias {
                    format!("import {{ {} }} from '{}';", a, path)
                } else {
                    format!("import '{}';", path)
                }
            }
            ScriptStatement::Export(name) => {
                format!("export {}", name)
            }
            ScriptStatement::Expression(expr) => expr.clone(),
            ScriptStatement::StateDeclaration(name, value) => {
                format!("const [{}, set{}] = orbis.state({});", name, name, value)
            }
            ScriptStatement::EffectDeclaration(body) => {
                format!("orbis.effect(() => {{ {} }});", body)
            }
            ScriptStatement::DerivedDeclaration(name, expr) => {
                format!("const {} = orbis.derived(() => {});", name, expr)
            }
        }
    }

    fn generate_script_block(&self, script: &Node) -> String {
        if let Node::ScriptBlock(block) = script {
            self.generate_js(&block.statements)
        } else if let Node::ServerBlock(block) = script {
            self.generate_js(&block.statements)
        } else {
            String::new()
        }
    }
}

impl Default for Generator {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct Output {
    pub html: String,
    pub css: String,
    pub js: String,
    pub components: Vec<String>,
}

impl Output {
    pub fn new() -> Self {
        Self {
            html: String::new(),
            css: String::new(),
            js: String::new(),
            components: Vec::new(),
        }
    }
}

impl Default for Output {
    fn default() -> Self {
        Self::new()
    }
}

pub fn compile(input: &str) -> Result<String, String> {
    let ast = crate::compiler::parser::parse(input).map_err(|e| e.to_string())?;
    
    let mut generator = Generator::new();
    let html = generator.generate_html(&ast);
    
    Ok(html)
}

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Node {
    Page(PageNode),
    Component(ComponentNode),
    Element(ElementNode),
    Text(TextNode),
    Expression(ExpressionNode),
    Conditional(ConditionalNode),
    Loop(LoopNode),
    Slot(SlotNode),
    StyleBlock(StyleBlockNode),
    ScriptBlock(ScriptBlockNode),
    ServerBlock(ServerBlockNode),
    Import(ImportNode),
    Directive(DirectiveNode),
    Property(PropertyNode),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageNode {
    pub name: String,
    pub props: Vec<PropDefinition>,
    pub children: Vec<Node>,
    pub style: Option<Box<Node>>,
    pub script: Option<Box<Node>>,
    pub components: Vec<Node>,
    pub layout: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentNode {
    pub name: String,
    pub props: Vec<PropDefinition>,
    pub children: Vec<Node>,
    pub style: Option<Box<Node>>,
    pub script: Option<Box<Node>>,
    pub slots: Vec<SlotDefinition>,
    pub extends: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropDefinition {
    pub name: String,
    pub prop_type: PropType,
    pub optional: bool,
    pub default: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropType {
    String,
    Number,
    Boolean,
    Array,
    Object,
    Function,
    Any,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementNode {
    pub tag: String,
    pub attributes: Vec<AttributeNode>,
    pub children: Vec<Node>,
    pub events: Vec<EventHandlerNode>,
    pub id: Option<String>,
    pub classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttributeNode {
    pub name: String,
    pub value: AttributeValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttributeValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Expression(String),
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventHandlerNode {
    pub name: String,
    pub handler: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextNode {
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionNode {
    pub expression: String,
    pub kind: ExpressionKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExpressionKind {
    Interpolation,
    Binding,
    Property,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalNode {
    pub condition: String,
    pub kind: ConditionalKind,
    pub consequent: Vec<Node>,
    pub alternate: Option<Vec<Node>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConditionalKind {
    If,
    Unless,
    Else,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopNode {
    pub iterator: String,
    pub iterable: String,
    pub kind: LoopKind,
    pub body: Vec<Node>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LoopKind {
    Each,
    Range,
    While,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotNode {
    pub name: Option<String>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlotDefinition {
    pub name: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleBlockNode {
    pub rules: Vec<StyleRule>,
    pub mixins: Vec<StyleMixin>,
    pub root_variables: Vec<StyleVariable>,
    pub media_queries: Vec<MediaQuery>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleRule {
    pub selector: String,
    pub properties: HashMap<String, String>,
    pub nested: Vec<StyleRule>,
    pub pseudo_classes: Vec<String>,
    pub parent_selector: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleMixin {
    pub name: String,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleVariable {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaQuery {
    pub condition: String,
    pub rules: Vec<StyleRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptBlockNode {
    pub statements: Vec<ScriptStatement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScriptStatement {
    VariableDeclaration(String, String),
    FunctionDeclaration(String, String),
    Import(String, Option<String>),
    Export(String),
    Expression(String),
    StateDeclaration(String, String),
    EffectDeclaration(String),
    DerivedDeclaration(String, String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerBlockNode {
    pub statements: Vec<ScriptStatement>,
    pub exports: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportNode {
    pub path: String,
    pub alias: Option<String>,
    pub module: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectiveNode {
    pub name: String,
    pub value: Option<String>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyNode {
    pub name: String,
    pub value: PropertyValue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PropertyValue {
    String(String),
    Expression(String),
    Children(Vec<Node>),
}

#[derive(Debug, Clone, Default)]
pub struct AST {
    pub pages: Vec<Node>,
    pub components: Vec<Node>,
    pub imports: Vec<ImportNode>,
    pub global_styles: Option<Box<Node>>,
}

impl AST {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: Node) {
        match &node {
            Node::Page(_) => self.pages.push(node),
            Node::Component(_) => self.components.push(node),
            _ => {}
        }
    }
}

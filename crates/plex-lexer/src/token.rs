use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    // Keywords
    Actor,
    As,
    Async,
    Await,
    Break,
    Const,
    Continue,
    Contract,
    Dyn,
    Effect,
    Else,
    Emit,
    Enum,
    Extern,
    False,
    Fn,
    For,
    Handle,
    If,
    Impl,
    Import,
    In,
    Let,
    Linear,
    Loop,
    Match,
    Message,
    Mod,
    Move,
    Mut,
    Package,
    Perform,
    Pub,
    Return,
    Self_,
    SelfType,
    Spawn,
    Static,
    Storage,
    Struct,
    Supervisor,
    Super,
    Trait,
    True,
    Try,
    Type,
    Unsafe,
    Use,
    Var,
    Where,
    While,
    With,
    Event,

    // Identifiers
    Identifier,

    // Literals
    IntegerLiteral,
    FloatLiteral,
    BooleanLiteral,
    CharLiteral,
    StringLiteral,
    ByteLiteral,
    ArrayLiteral,
    TupleLiteral,

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,

    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Spaceship,

    And,
    Or,
    Not,

    BitAnd,
    BitOr,
    BitXor,
    BitNot,
    Shl,
    Shr,

    Assign,
    PlusAssign,
    MinusAssign,
    StarAssign,
    SlashAssign,
    PercentAssign,
    StarStarAssign,
    AndAssign,
    OrAssign,
    XorAssign,
    ShlAssign,
    ShrAssign,

    Range,
    RangeIncl,
    Question,
    DoubleQuestion,
    PipeRight,
    LeftPipe,
    Arrow,
    FatArrow,
    DoubleColon,
    At,
    Hash,
    Dollar,

    // Punctuation
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Semicolon,
    Colon,
    Dot,
    DotDot,

    // Comments
    LineComment,
    BlockComment,
    DocComment,

    // Special
    Eof,
    Error,
    Whitespace,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Char(char),
    Bytes(Vec<u8>),
    None,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: TokenValue,
    pub line: usize,
    pub column: usize,
    pub filename: Option<String>,
    pub suffix: Option<String>,
}

impl Token {
    pub fn new(
        token_type: TokenType,
        value: TokenValue,
        line: usize,
        column: usize,
        filename: Option<String>,
        suffix: Option<String>,
    ) -> Self {
        Self {
            token_type,
            value,
            line,
            column,
            filename,
            suffix,
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value_str = match &self.value {
            TokenValue::String(s) => format!("{:?}", s),
            TokenValue::Integer(i) => i.to_string(),
            TokenValue::Float(fl) => fl.to_string(),
            TokenValue::Boolean(b) => b.to_string(),
            TokenValue::Char(c) => format!("{:?}", c),
            TokenValue::Bytes(b) => format!("b{:?}", String::from_utf8_lossy(b)),
            TokenValue::None => "None".to_string(),
        };

        let suffix_str = if let Some(suffix) = &self.suffix {
            format!(", suffix={:?}", suffix)
        } else {
            String::new()
        };

        let filename_str = if let Some(filename) = &self.filename {
            format!(", file={}", filename)
        } else {
            String::new()
        };

        write!(
            f,
            "Token({:?}, {}{}, line={}, col={}{})",
            self.token_type, value_str, suffix_str, self.line, self.column, filename_str
        )
    }
}

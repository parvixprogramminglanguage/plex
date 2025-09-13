use lazy_static::lazy_static;
use std::collections::HashMap;

use crate::token::TokenType;

lazy_static! {
    pub static ref KEYWORDS: HashMap<&'static str, TokenType> = {
        let mut m = HashMap::new();
        m.insert("actor", TokenType::Actor);
        m.insert("as", TokenType::As);
        m.insert("async", TokenType::Async);
        m.insert("await", TokenType::Await);
        m.insert("break", TokenType::Break);
        m.insert("const", TokenType::Const);
        m.insert("continue", TokenType::Continue);
        m.insert("contract", TokenType::Contract);
        m.insert("dyn", TokenType::Dyn);
        m.insert("effect", TokenType::Effect);
        m.insert("else", TokenType::Else);
        m.insert("emit", TokenType::Emit);
        m.insert("enum", TokenType::Enum);
        m.insert("extern", TokenType::Extern);
        m.insert("false", TokenType::False);
        m.insert("fn", TokenType::Fn);
        m.insert("for", TokenType::For);
        m.insert("handle", TokenType::Handle);
        m.insert("if", TokenType::If);
        m.insert("impl", TokenType::Impl);
        m.insert("import", TokenType::Import);
        m.insert("in", TokenType::In);
        m.insert("let", TokenType::Let);
        m.insert("linear", TokenType::Linear);
        m.insert("loop", TokenType::Loop);
        m.insert("match", TokenType::Match);
        m.insert("message", TokenType::Message);
        m.insert("mod", TokenType::Mod);
        m.insert("move", TokenType::Move);
        m.insert("mut", TokenType::Mut);
        m.insert("package", TokenType::Package);
        m.insert("perform", TokenType::Perform);
        m.insert("pub", TokenType::Pub);
        m.insert("return", TokenType::Return);
        m.insert("self", TokenType::Self_);
        m.insert("Self", TokenType::SelfType);
        m.insert("spawn", TokenType::Spawn);
        m.insert("static", TokenType::Static);
        m.insert("storage", TokenType::Storage);
        m.insert("struct", TokenType::Struct);
        m.insert("supervisor", TokenType::Supervisor);
        m.insert("super", TokenType::Super);
        m.insert("trait", TokenType::Trait);
        m.insert("true", TokenType::True);
        m.insert("try", TokenType::Try);
        m.insert("type", TokenType::Type);
        m.insert("unsafe", TokenType::Unsafe);
        m.insert("use", TokenType::Use);
        m.insert("var", TokenType::Var);
        m.insert("where", TokenType::Where);
        m.insert("while", TokenType::While);
        m.insert("with", TokenType::With);
        m.insert("event", TokenType::Event);
        m
    };

    pub static ref OPERATORS: HashMap<&'static str, TokenType> = {
        let mut m = HashMap::new();
        m.insert("+", TokenType::Plus);
        m.insert("-", TokenType::Minus);
        m.insert("*", TokenType::Star);
        m.insert("/", TokenType::Slash);
        m.insert("%", TokenType::Percent);
        m.insert("**", TokenType::StarStar);

        m.insert("==", TokenType::Eq);
        m.insert("!=", TokenType::Ne);
        m.insert("<", TokenType::Lt);
        m.insert("<=", TokenType::Le);
        m.insert(">", TokenType::Gt);
        m.insert(">=", TokenType::Ge);
        m.insert("<=>", TokenType::Spaceship);

        m.insert("&&", TokenType::And);
        m.insert("||", TokenType::Or);
        m.insert("!", TokenType::Not);

        m.insert("&", TokenType::BitAnd);
        m.insert("|", TokenType::BitOr);
        m.insert("^", TokenType::BitXor);
        m.insert("~", TokenType::BitNot);
        m.insert("<<", TokenType::Shl);
        m.insert(">>", TokenType::Shr);

        m.insert("=", TokenType::Assign);
        m.insert("+=", TokenType::PlusAssign);
        m.insert("-=", TokenType::MinusAssign);
        m.insert("*=", TokenType::StarAssign);
        m.insert("/=", TokenType::SlashAssign);
        m.insert("%=", TokenType::PercentAssign);
        m.insert("**=", TokenType::StarStarAssign);
        m.insert("&=", TokenType::AndAssign);
        m.insert("|=", TokenType::OrAssign);
        m.insert("^=", TokenType::XorAssign);
        m.insert("<<=", TokenType::ShlAssign);
        m.insert(">>=", TokenType::ShrAssign);

        m.insert("..", TokenType::Range);
        m.insert("..=", TokenType::RangeIncl);
        m.insert("?", TokenType::Question);
        m.insert("??", TokenType::DoubleQuestion);
        m.insert("|>", TokenType::PipeRight);
        m.insert("<|", TokenType::LeftPipe);
        m.insert("->", TokenType::Arrow);
        m.insert("=>", TokenType::FatArrow);
        m.insert("::", TokenType::DoubleColon);
        m.insert("@", TokenType::At);
        m.insert("#", TokenType::Hash);
        m.insert("$", TokenType::Dollar);
        m
    };

    pub static ref PUNCTUATION: HashMap<&'static str, TokenType> = {
        let mut m = HashMap::new();
        m.insert("(", TokenType::LParen);
        m.insert(")", TokenType::RParen);
        m.insert("[", TokenType::LBracket);
        m.insert("]", TokenType::RBracket);
        m.insert("{", TokenType::LBrace);
        m.insert("}", TokenType::RBrace);
        m.insert(",", TokenType::Comma);
        m.insert(";", TokenType::Semicolon);
        m.insert(":", TokenType::Colon);
        m.insert(".", TokenType::Dot);
        m
    };
}

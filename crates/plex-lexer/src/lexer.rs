use crate::cursor::Cursor;
use crate::error::LexerError;
use crate::keywords::{KEYWORDS, OPERATORS, PUNCTUATION};
use crate::token::{Token, TokenType, TokenValue};

pub struct Lexer<'a> {
    cursor: Cursor<'a>,
    tokens: Vec<Token>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str, filename: Option<String>) -> Self {
        Self {
            cursor: Cursor::new(source, filename),
            tokens: Vec::new(),
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        while !self.cursor.is_eof() {
            let (line, col) = self.cursor.get_position();

            if let Some(&c) = self.cursor.current_char() {
                if c.is_whitespace() {
                    self.skip_whitespace()?;
                    continue;
                }

                if c == '/' {
                    if let Some(&next) = self.cursor.peek() {
                        if next == '/' {
                            self.handle_line_comment()?;
                            continue;
                        } else if next == '*' {
                            self.handle_block_comment()?;
                            continue;
                        }
                    }
                }

                if c.is_alphabetic() || c == '_' {
                    self.handle_identifier_or_keyword()?;
                    continue;
                }

                if c.is_ascii_digit() {
                    self.handle_number()?;
                    continue;
                }

                if c == '.' {
                    if let Some(&next) = self.cursor.peek() {
                        if next.is_ascii_digit() {
                            self.handle_decimal_number()?;
                            continue;
                        }
                    }
                }

                if c == '"' || c == '\'' {
                    self.handle_string_or_char(c)?;
                    continue;
                }

                if c == 'b' {
                    if let Some(&next) = self.cursor.peek() {
                        if next == '"' || next == '\'' {
                            self.handle_byte_literal()?;
                            continue;
                        }
                    }
                }

                if c == 'r' {
                    if let Some(&next) = self.cursor.peek() {
                        if next == '"' || next == '\'' {
                            self.handle_raw_string()?;
                            continue;
                        }
                    }
                }

                if OPERATORS.contains_key(&c.to_string().as_str())
                    || PUNCTUATION.contains_key(&c.to_string().as_str())
                {
                    self.handle_operator_or_punctuation()?;
                    continue;
                }

                return Err(LexerError {
                    message: format!("Unexpected character: {:?}", c),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            }
        }

        let (line, col) = self.cursor.get_position();
        self.tokens.push(Token::new(
            TokenType::Eof,
            TokenValue::None,
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(self.tokens.clone())
    }

    fn skip_whitespace(&mut self) -> Result<(), LexerError> {
        while let Some(&c) = self.cursor.current_char() {
            if !c.is_whitespace() {
                break;
            }
            self.cursor.advance();
        }
        Ok(())
    }

    fn handle_line_comment(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let start_pos = self.cursor.pos;

        // Skip '//'
        self.cursor.advance();
        self.cursor.advance();

        while let Some(&c) = self.cursor.current_char() {
            if c == '\n' {
                break;
            }
            self.cursor.advance();
        }

        let content = self
            .cursor
            .slice(start_pos + 2, self.cursor.pos)
            .to_string();
        let token_type = if content.starts_with("!") || content.starts_with("/") {
            TokenType::DocComment
        } else {
            TokenType::LineComment
        };

        self.tokens.push(Token::new(
            token_type,
            TokenValue::String(content),
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_block_comment(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let start_pos = self.cursor.pos;

       
        self.cursor.advance();
        self.cursor.advance();

        let mut depth = 1;
        while depth > 0 {
            if let Some(c) = self.cursor.advance() {
                if c == '/' {
                    if let Some(&'*') = self.cursor.current_char() {
                        self.cursor.advance();
                        depth += 1;
                    }
                } else if c == '*' {
                    if let Some(&'/') = self.cursor.current_char() {
                        self.cursor.advance();
                        depth -= 1;
                    }
                }
            } else {
                return Err(LexerError {
                    message: "Unterminated block comment".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            }
        }

        let content = self
            .cursor
            .slice(start_pos + 2, self.cursor.pos - 2)
            .to_string();
        let token_type = if content.starts_with('*') || content.starts_with("!*") {
            TokenType::DocComment
        } else {
            TokenType::BlockComment
        };

        self.tokens.push(Token::new(
            token_type,
            TokenValue::String(content),
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_identifier_or_keyword(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let start_pos = self.cursor.pos;

        while let Some(&c) = self.cursor.current_char() {
            if !(c.is_alphanumeric() || c == '_') {
                break;
            }
            self.cursor.advance();
        }

        let identifier = self.cursor.slice(start_pos, self.cursor.pos).to_string();

        let token_type = if let Some(&keyword_type) = KEYWORDS.get(identifier.as_str()) {
            keyword_type
        } else {
            TokenType::Identifier
        };

        self.tokens.push(Token::new(
            token_type,
            TokenValue::String(identifier),
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_number(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let start_pos = self.cursor.pos;

        let mut is_float = false;
        let mut has_exponent = false;

        while let Some(&c) = self.cursor.current_char() {
            if c.is_ascii_digit() {
                self.cursor.advance();
            } else if c == '.' {
                if let Some(&next) = self.cursor.peek() {
                    if next.is_ascii_digit() {
                        is_float = true;
                        self.cursor.advance();
                    } else {
                        break;
                    }
                }
            } else if c == 'e' || c == 'E' {
                has_exponent = true;
                self.cursor.advance();
                if let Some(&next) = self.cursor.current_char() {
                    if next == '+' || next == '-' {
                        self.cursor.advance();
                    }
                }
            } else {
                break;
            }
        }

        let number_str = self.cursor.slice(start_pos, self.cursor.pos).to_string();

        if is_float || has_exponent {
            match number_str.parse::<f64>() {
                Ok(float_value) => {
                    self.tokens.push(Token::new(
                        TokenType::FloatLiteral,
                        TokenValue::Float(float_value),
                        line,
                        col,
                        self.cursor.filename.clone(),
                        None,
                    ));
                }
                Err(_) => {
                    return Err(LexerError {
                        message: format!("Invalid float literal: {}", number_str),
                        line,
                        column: col,
                        filename: self.cursor.filename.clone(),
                    });
                }
            }
        } else {
            match number_str.parse::<i64>() {
                Ok(int_value) => {
                    self.tokens.push(Token::new(
                        TokenType::IntegerLiteral,
                        TokenValue::Integer(int_value),
                        line,
                        col,
                        self.cursor.filename.clone(),
                        None,
                    ));
                }
                Err(_) => {
                    return Err(LexerError {
                        message: format!("Invalid integer literal: {}", number_str),
                        line,
                        column: col,
                        filename: self.cursor.filename.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn handle_decimal_number(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let start_pos = self.cursor.pos;

        // Skip the decimal point
        self.cursor.advance();

        while let Some(&c) = self.cursor.current_char() {
            if !c.is_ascii_digit() {
                break;
            }
            self.cursor.advance();
        }

        let number_str = format!("0.{}", self.cursor.slice(start_pos + 1, self.cursor.pos));

        match number_str.parse::<f64>() {
            Ok(float_value) => {
                self.tokens.push(Token::new(
                    TokenType::FloatLiteral,
                    TokenValue::Float(float_value),
                    line,
                    col,
                    self.cursor.filename.clone(),
                    None,
                ));
            }
            Err(_) => {
                return Err(LexerError {
                    message: format!("Invalid float literal: {}", number_str),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            }
        }

        Ok(())
    }

    fn handle_string_or_char(&mut self, quote_char: char) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let _start_pos = self.cursor.pos;

        // Skip opening quote
        self.cursor.advance();

        let mut value = String::new();
        let mut escaped = false;

        while let Some(c) = self.cursor.advance() {
            if escaped {
                match c {
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    '0' => value.push('\0'),
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    '\'' => value.push('\''),
                    _ => {
                        return Err(LexerError {
                            message: format!("Invalid escape sequence: \\{}", c),
                            line,
                            column: col,
                            filename: self.cursor.filename.clone(),
                        });
                    }
                }
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == quote_char {
                break;
            } else if c == '\n' {
                return Err(LexerError {
                    message: "Unterminated string literal".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            } else {
                value.push(c);
            }
        }

        let token_type = if quote_char == '\'' {
            if value.chars().count() != 1 {
                return Err(LexerError {
                    message: "Character literal must contain exactly one character".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            }
            TokenType::CharLiteral
        } else {
            TokenType::StringLiteral
        };

        let token_value = if quote_char == '\'' {
            TokenValue::Char(value.chars().next().unwrap())
        } else {
            TokenValue::String(value)
        };

        self.tokens.push(Token::new(
            token_type,
            token_value,
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_byte_literal(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let _start_pos = self.cursor.pos;

        // Skip 'b' and opening quote
        self.cursor.advance();
        let quote_char = self.cursor.advance().unwrap();

        let mut bytes = Vec::new();
        let mut escaped = false;

        while let Some(c) = self.cursor.advance() {
            if escaped {
                let byte = match c {
                    'n' => b'\n',
                    'r' => b'\r',
                    't' => b'\t',
                    '0' => b'\0',
                    '\\' => b'\\',
                    '"' => b'"',
                    '\'' => b'\'',
                    _ => {
                        return Err(LexerError {
                            message: format!("Invalid escape sequence: \\{}", c),
                            line,
                            column: col,
                            filename: self.cursor.filename.clone(),
                        });
                    }
                };
                bytes.push(byte);
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == quote_char {
                break;
            } else if c == '\n' {
                return Err(LexerError {
                    message: "Unterminated byte literal".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            } else if c.is_ascii() {
                bytes.push(c as u8);
            } else {
                return Err(LexerError {
                    message: "Non-ASCII character in byte literal".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            }
        }

        self.tokens.push(Token::new(
            TokenType::ByteLiteral,
            TokenValue::Bytes(bytes),
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_raw_string(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let _start_pos = self.cursor.pos;

        // Skip 'r' and opening quote
        self.cursor.advance();
        let quote_char = self.cursor.advance().unwrap();

        let mut value = String::new();

        while let Some(c) = self.cursor.advance() {
            if c == quote_char {
                break;
            } else if c == '\n' {
                return Err(LexerError {
                    message: "Unterminated raw string literal".to_string(),
                    line,
                    column: col,
                    filename: self.cursor.filename.clone(),
                });
            } else {
                value.push(c);
            }
        }

        self.tokens.push(Token::new(
            TokenType::StringLiteral,
            TokenValue::String(value),
            line,
            col,
            self.cursor.filename.clone(),
            None,
        ));

        Ok(())
    }

    fn handle_operator_or_punctuation(&mut self) -> Result<(), LexerError> {
        let (line, col) = self.cursor.get_position();
        let _start_pos = self.cursor.pos;

        let mut current = String::new();
        current.push(self.cursor.advance().unwrap());

        // Try to match multi-character operators
        while let Some(&next) = self.cursor.current_char() {
            let candidate = format!("{}{}", current, next);
            if OPERATORS.contains_key(candidate.as_str()) {
                current.push(self.cursor.advance().unwrap());
            } else {
                break;
            }
        }

        if let Some(&token_type) = OPERATORS.get(current.as_str()) {
            self.tokens.push(Token::new(
                token_type,
                TokenValue::None,
                line,
                col,
                self.cursor.filename.clone(),
                None,
            ));
        } else if let Some(&token_type) = PUNCTUATION.get(current.as_str()) {
            self.tokens.push(Token::new(
                token_type,
                TokenValue::None,
                line,
                col,
                self.cursor.filename.clone(),
                None,
            ));
        } else {
            return Err(LexerError {
                message: format!("Unknown operator: {}", current),
                line,
                column: col,
                filename: self.cursor.filename.clone(),
            });
        }

        Ok(())
    }
}

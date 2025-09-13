use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug)]
pub struct Cursor<'a> {
    pub source: &'a str,
    pub filename: Option<String>,
    pub chars: Peekable<Chars<'a>>,
    pub pos: usize,
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(source: &'a str, filename: Option<String>) -> Self {
        Self {
            source,
            filename,
            chars: source.chars().peekable(),
            pos: 0,
            line: 1,
            column: 1,
            length: source.len(),
        }
    }

    pub fn advance(&mut self) -> Option<char> {
        if let Some(c) = self.chars.next() {
            self.pos += c.len_utf8();
            if c == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
            Some(c)
        } else {
            None
        }
    }

    pub fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    pub fn current_char(&mut self) -> Option<&char> {
        self.peek()
    }

    pub fn is_eof(&mut self) -> bool {
        self.peek().is_none()
    }

    pub fn get_position(&self) -> (usize, usize) {
        (self.line, self.column)
    }

    pub fn slice(&self, start: usize, end: usize) -> &'a str {
        &self.source[start..end]
    }
}

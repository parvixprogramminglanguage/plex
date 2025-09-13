//! plex-lexer - module of the Plex language

pub fn hello() -> &'static str {
    "Hello from plex-lexer!"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from plex-lexer!");
    }
}

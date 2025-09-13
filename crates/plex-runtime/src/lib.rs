//! plex-runtime - module of the Plex language

pub fn hello() -> &'static str {
    "Hello from plex-runtime!"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from plex-runtime!");
    }
}

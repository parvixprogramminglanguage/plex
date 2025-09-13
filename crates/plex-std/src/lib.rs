//! plex-std - module of the Plex language

pub fn hello() -> &'static str {
    "Hello from plex-std!"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from plex-std!");
    }
}

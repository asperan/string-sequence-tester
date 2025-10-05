/// The content of a line, with a [LineModifier].
#[derive(Debug, Clone)]
pub struct Line {
    content: String,
    modifier: LineModifier,
}

impl Line {
    /// Creates a Verbatim line
    pub fn verbatim(s: &str) -> Self {
        Line { content: s.to_owned(), modifier: LineModifier::Verbatim }
    }

    /// Creates a Trimmed line
    pub fn trimmed(s: &str) -> Self {
        Line { content: s.to_owned(), modifier: LineModifier::Trimmed }
    }

    /// Checks whether the given, modified line is equal to the internal line of this object.
    pub(crate) fn accept(&self, s: &str) -> bool {
        match self.modifier {
            LineModifier::Verbatim => self.content == s,
            LineModifier::Trimmed => self.content == s.trim(),
        }
    }
}

/// Line modifiers.
#[derive(Debug, Clone, Copy)]
pub enum LineModifier {
    /// The line shall be checked as-is.
    Verbatim,
    /// The line shall be checked with whitespaces trimmed at both ends of it.
    Trimmed,
}

#[cfg(test)]
mod test {
    use crate::Line;

    #[test]
    fn test_verbatim_accept() {
        let l1 = Line::verbatim("test");
        let l2 = Line::verbatim("  test");
        assert!(l1.accept("test"));
        assert!(!l1.accept("  test"));
        assert!(l2.accept("  test"));
        assert!(!l2.accept("test"));
        assert!(!l1.accept("wrong"));
    }

    #[test]
    fn test_trimmed_accept() {
        let l1 = Line::trimmed("test");
        assert!(l1.accept("test"));
        assert!(l1.accept("  test"));
        assert!(l1.accept("test  "));
        assert!(!l1.accept("wrong"));
        assert!(!l1.accept("  wrong"));
    }
}

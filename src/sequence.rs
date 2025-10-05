use crate::Line;

/// A sequence of consecutive lines.
#[derive(Debug, Clone)]
pub struct Sequence {
    sequence: Vec<Line>,
}

impl Sequence {
    /// Creates a new lines sequence.
    ///
    /// Panics if the sequence is empty.
    pub fn new(sequence: Vec<Line>) -> Self {
        if sequence.is_empty() {
            panic!("A test sequence cannot be empty");
        }
        Sequence { sequence }
    }

    /// Checks whether the internal sequence is contained in the given lines.
    ///
    /// Returns the first line index (0-based) that contains the sequence.
    pub(crate) fn accept(&self, lines: &[String]) -> Option<usize> {
        for l_i in 0..lines.len() {
            let mut matched_lines: usize = 0;
            if self
                .sequence
                .first()
                .expect("Sequence indexes are checked")
                .accept(lines.get(l_i).expect("Lines indexes are checked"))
            {
                for s_i in 0..self.sequence.len() {
                    if l_i + s_i >= lines.len() {
                        return None;
                    }
                    if self
                        .sequence
                        .get(s_i)
                        .expect("Sequence indexes are checked")
                        .accept(lines.get(l_i + s_i).expect("Lines indexes are checked"))
                    {
                        matched_lines += 1;
                    }
                }
            }
            if matched_lines == self.sequence.len() {
                return Some(l_i);
            }
        }
        None
    }
}

#[cfg(test)]
mod test {
    use crate::{Line, Sequence};

    #[test]
    fn test_sequence() {
        let s = Sequence::new(vec![
            Line::verbatim("My test"),
            Line::verbatim("splitted string"),
        ]);
        let t1: Vec<String> = concat!("This is\n", "My test\n", "splitted string")
            .lines()
            .map(|it| it.to_owned())
            .collect();
        assert!(s.accept(&t1).is_some());
    }

    #[test]
    fn test_splitted_sequence() {
        let s = Sequence::new(vec![
            Line::verbatim("This is"),
            Line::verbatim("splitted string"),
        ]);
        let t1: Vec<String> = concat!("This is\n", "My test\n", "splitted string")
            .lines()
            .map(|it| it.to_owned())
            .collect();
        assert!(s.accept(&t1).is_none());
    }

    #[test]
    fn test_partial_match() {
        let s = Sequence::new(vec![
            Line::verbatim("splitted string"),
            Line::verbatim("is in"),
            Line::verbatim("another castle"),
        ]);
        let t1: Vec<String> = concat!("This is\n", "My test\n", "splitted string")
            .lines()
            .map(|it| it.to_owned())
            .collect();
        assert!(s.accept(&t1).is_none());
    }

}

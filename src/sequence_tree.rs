use crate::Sequence;

/// A Sequence logical tree for complex conditions.
#[derive(Debug, Clone)]
pub enum SequenceTree {
    /// A plain [Sequence].
    Sequence(Sequence),
    /// A tree where both [Sequence]s must be found.
    And(Box<SequenceTree>, Box<SequenceTree>),
    /// A tree where at least one [Sequence] must be found.
    Or(Box<SequenceTree>, Box<SequenceTree>),
}

impl SequenceTree {
    /// Checks whether the given lines contain the configured sequences.
    pub fn accept(&self, lines: &[String]) -> bool {
        match self {
            Self::Sequence(s) => s.accept(lines).is_some(),
            Self::Or(first, second) => first.accept(lines) || second.accept(lines),
            Self::And(first, second) => first.accept(lines) && second.accept(lines),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Line, Sequence, SequenceTree};

    const FULL_TEXT: &str = concat!(
        "First line\n",
        "Second line\n",
        "Third line\n",
        "Fourth line\n",
        "Fifth line\n",
        "Sixth line\n",
        "Seventh line\n",
        "Eighth line\n",
        "Ninth line\n",
        "Tenth line\n",
        "Eleventh line\n",
    );

    #[test]
    fn test_single_sequence() {
        let s = Sequence::new(vec![
            Line::verbatim("First line"),
            Line::verbatim("Second line"),
        ]);
        let t = SequenceTree::Sequence(s.clone());
        let lines: Vec<String> = FULL_TEXT.lines().map(|it| it.to_owned()).collect();
        assert_eq!(s.accept(&lines).is_some(), t.accept(&lines))
    }

    #[test]
    fn test_logical_and() {
        let s1 = Sequence::new(vec![
            Line::verbatim("First line"),
            Line::verbatim("Second line"),
        ]);
        let s2 = Sequence::new(vec![
            Line::verbatim("Tenth line"),
            Line::verbatim("Eleventh line"),
        ]);
        let t = SequenceTree::And(
            SequenceTree::Sequence(s1.clone()).into(),
            SequenceTree::Sequence(s2.clone()).into(),
        );
        let lines: Vec<String> = FULL_TEXT.lines().map(|it| it.to_owned()).collect();
        assert_eq!(
            s1.accept(&lines).is_some() && s2.accept(&lines).is_some(),
            t.accept(&lines)
        );
    }

    #[test]
    fn test_logical_or() {
        let s1 = Sequence::new(vec![
            Line::verbatim("First line"),
            Line::verbatim("Second line"),
        ]);
        let s2 = Sequence::new(vec![
            Line::verbatim("Another line"),
            Line::verbatim("that does not exist"),
        ]);
        let s3 = Sequence::new(vec![
            Line::verbatim("Lorem ipsum"),
            Line::verbatim("not matching"),
        ]);
        let s4 = Sequence::new(vec![
            Line::verbatim("Tenth line"),
            Line::verbatim("Eleventh line"),
        ]);
        let t1 = SequenceTree::Or(
            SequenceTree::Sequence(s1.clone()).into(),
            SequenceTree::Sequence(s2.clone()).into(),
        );
        let t2 = SequenceTree::Or(
            SequenceTree::Sequence(s3.clone()).into(),
            SequenceTree::Sequence(s4.clone()).into(),
        );
        let lines: Vec<String> = FULL_TEXT.lines().map(|it| it.to_owned()).collect();
        assert_eq!(
            s1.accept(&lines).is_some() || s2.accept(&lines).is_some(),
            t1.accept(&lines)
        );
        assert_eq!(
            s3.accept(&lines).is_some() || s4.accept(&lines).is_some(),
            t2.accept(&lines)
        );
    }
}

//! The queries: what is written `#` then its name, in a sandbox.

// ============================================================================
// Query
// ============================================================================

/// what is written `#` then its name, one token, in a sandbox
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Eval,
    Check,
    Help,
}

impl Query {
    /// the queries, in the order of the grammar
    pub const ALL: [Query; 3] = [Query::Eval, Query::Check, Query::Help];

    /// its text, with the `#`
    pub fn text(self) -> &'static str {
        match self {
            Query::Eval => "#eval",
            Query::Check => "#check",
            Query::Help => "#help",
        }
    }

    /// the query named `name`, without the `#`
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|query| query.text()[1..] == *name)
    }
}

impl std::fmt::Display for Query {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text())
    }
}

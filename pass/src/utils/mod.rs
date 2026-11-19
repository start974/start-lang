//! What several passes share: the spans of `chumsky` (`chumsky_span`), the
//! names of the grammar in the errors (`grammar`).

pub(crate) mod chumsky_span;
pub(crate) mod grammar;

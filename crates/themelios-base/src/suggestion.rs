//! Machine-applicable fixes on a diagnostic (docs/design/base.md §6.6;
//! ruling 0001). A suggestion is plain data: a message, the edits that
//! make it, and how far a tool may trust it. Construction guards the
//! list; fitting the list to a text is a separate door, because a span
//! is text-independent.

use std::fmt;

use crate::source::{SourceId, Sources};
use crate::span::Location;

/// How far a tool may trust a suggestion. Closed; each variant has a
/// producer (base.md §6.6). `Unspecified` is not carried: themelios has
/// no legacy producer that never stated a level, and a variant nothing
/// constructs is a false claim.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Applicability {
    /// Applying it is correct and a tool may apply it without asking.
    MachineApplicable,
    /// A plausible fix a person must review; never applied unasked.
    MaybeIncorrect,
    /// The replacement holds placeholder text the person must fill in.
    HasPlaceholders,
}

/// Replace the bytes of `location` with `replacement`. An empty span
/// inserts; an empty replacement deletes. Plain data: any pair is a
/// valid value (base.md §6.6).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Edit {
    /// The bytes the replacement stands in for.
    pub location: Location,
    /// The text those bytes become. Empty deletes.
    pub replacement: String,
}

/// Why `Suggestion::new` refused. Each variant is the condition itself
/// (base.md §3.2, §6.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SuggestionRefusal {
    /// The message is empty; every view prints it.
    EmptyMessage,
    /// A suggestion with no edit changes nothing.
    NoEdits,
    /// `edits[later]` sorts before `edits[earlier]`.
    OutOfOrder {
        /// The earlier index.
        earlier: usize,
        /// The later index, whose location sorts strictly before
        /// `earlier`'s.
        later: usize,
    },
    /// Two edits in one source cover a common byte.
    Overlap {
        /// The earlier index.
        earlier: usize,
        /// The later index.
        later: usize,
    },
}

impl fmt::Display for SuggestionRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SuggestionRefusal::EmptyMessage => {
                f.write_str("the suggestion message is empty; every view prints it")
            }
            SuggestionRefusal::NoEdits => f.write_str("a suggestion with no edit changes nothing"),
            SuggestionRefusal::OutOfOrder { earlier, later } => write!(
                f,
                "edit {later} sorts before edit {earlier}; edits are ordered by location, source then span"
            ),
            SuggestionRefusal::Overlap { earlier, later } => {
                write!(f, "edits {earlier} and {later} cover a common byte")
            }
        }
    }
}

impl std::error::Error for SuggestionRefusal {}

/// Why `Suggestion::fits` refused. Each variant is the condition itself
/// (base.md §3.2, §6.6). The index names the edit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FitRefusal {
    /// The catalog cannot resolve the edit's source text.
    UnresolvedSource {
        /// The edit's index.
        edit: usize,
        /// The source the catalog could not resolve.
        source: SourceId,
    },
    /// The edit's span ends past the text.
    OutOfBounds {
        /// The edit's index.
        edit: usize,
    },
    /// The edit's span starts or ends inside a character.
    NotCharBoundary {
        /// The edit's index.
        edit: usize,
    },
}

impl fmt::Display for FitRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FitRefusal::UnresolvedSource { edit, source } => write!(
                f,
                "edit {edit} names source {}, which the catalog cannot resolve",
                source.get()
            ),
            FitRefusal::OutOfBounds { edit } => {
                write!(f, "edit {edit}'s span ends past the text")
            }
            FitRefusal::NotCharBoundary { edit } => {
                write!(f, "edit {edit}'s span starts or ends inside a character")
            }
        }
    }
}

impl std::error::Error for FitRefusal {}

/// One fix: a message, the edits that make it, and how far to trust it.
/// The edit list is sorted and non-overlapping; `new` refuses anything
/// else and does not repair it (base.md §6.6).
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Suggestion {
    message: String,
    edits: Vec<Edit>,
    applicability: Applicability,
}

impl Suggestion {
    /// Refuses an empty message, an empty edit list, an out-of-order
    /// list, or an overlapping list, in that order. An out-of-order or
    /// overlapping refusal names the first adjacent pair that breaks
    /// the rule, reading the list from the front. Edits that touch
    /// (`earlier.end == later.start`) are admitted, and so are several
    /// insertions at one offset; those apply in list order. Does not
    /// sort or merge. O(edits) (base.md §6.6, §9).
    ///
    /// ```
    /// use themelios_base::diagnostic::{Applicability, Edit, Suggestion};
    /// use themelios_base::source::SourceId;
    /// use themelios_base::span::{ByteOffset, Location, Span};
    ///
    /// let suggestion = Suggestion::new(
    ///     "remove the trailing comma".into(),
    ///     vec![Edit {
    ///         location: Location {
    ///             source: SourceId::new(0),
    ///             span: Span::new(ByteOffset::new(6), ByteOffset::new(7))?,
    ///         },
    ///         replacement: String::new(),
    ///     }],
    ///     Applicability::MachineApplicable,
    /// )?;
    /// assert_eq!(suggestion.edits().len(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new(
        message: String,
        edits: Vec<Edit>,
        applicability: Applicability,
    ) -> Result<Suggestion, SuggestionRefusal> {
        if message.is_empty() {
            return Err(SuggestionRefusal::EmptyMessage);
        }
        if edits.is_empty() {
            return Err(SuggestionRefusal::NoEdits);
        }
        for index in 0..edits.len() - 1 {
            if edits[index + 1].location < edits[index].location {
                return Err(SuggestionRefusal::OutOfOrder {
                    earlier: index,
                    later: index + 1,
                });
            }
        }
        for index in 0..edits.len() - 1 {
            let earlier = &edits[index];
            let later = &edits[index + 1];
            if earlier.location.source == later.location.source
                && earlier.location.span.end() > later.location.span.start()
            {
                return Err(SuggestionRefusal::Overlap {
                    earlier: index,
                    later: index + 1,
                });
            }
        }
        Ok(Suggestion {
            message,
            edits,
            applicability,
        })
    }

    /// The message every view prints. Never empty. Total; O(1).
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The edits, in list order. Total; O(1).
    pub fn edits(&self) -> &[Edit] {
        &self.edits
    }

    /// How far a tool may trust the suggestion. Total; O(1).
    pub fn applicability(&self) -> Applicability {
        self.applicability
    }

    /// Check every edit against the text it addresses. The first edit
    /// that fails names the refusal: unresolved text, then a span past
    /// the text, then an endpoint inside a character — the same order
    /// and the same boundary rules as `Source::slice` (base.md §3.2,
    /// §6.6). O(edits).
    pub fn fits(&self, sources: &impl Sources) -> Result<(), FitRefusal> {
        for (index, edit) in self.edits.iter().enumerate() {
            let Some(text) = sources.text(edit.location.source) else {
                return Err(FitRefusal::UnresolvedSource {
                    edit: index,
                    source: edit.location.source,
                });
            };
            let span = edit.location.span;
            let start = span.start().get() as usize;
            let end = span.end().get() as usize;
            if end > text.len() {
                return Err(FitRefusal::OutOfBounds { edit: index });
            }
            if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
                return Err(FitRefusal::NotCharBoundary { edit: index });
            }
        }
        Ok(())
    }
}

/// The text after `edits`, applied from the end so earlier offsets stay
/// valid. Insertions at one offset land in list order. Total: an edit
/// whose span does not fit the text it meets is left unapplied, so a
/// caller that skipped `fits` still cannot panic. The view calls this
/// only after `fits` succeeded on the same text.
pub(crate) fn splice(text: &str, edits: &[Edit]) -> String {
    let mut out = text.to_owned();
    for edit in edits.iter().rev() {
        let start = edit.location.span.start().get() as usize;
        let end = edit.location.span.end().get() as usize;
        if end <= out.len() && out.is_char_boundary(start) && out.is_char_boundary(end) {
            out.replace_range(start..end, &edit.replacement);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{SliceRefusal, Source, SourceId, SourceSet};
    use crate::span::{ByteOffset, Span};

    fn at(source: u32, start: u32, end: u32, replacement: &str) -> Edit {
        Edit {
            location: Location {
                source: SourceId::new(source),
                span: Span::new(ByteOffset::new(start), ByteOffset::new(end))
                    .expect("ordered endpoints"),
            },
            replacement: replacement.to_owned(),
        }
    }

    fn suggestion(edits: Vec<Edit>) -> Result<Suggestion, SuggestionRefusal> {
        Suggestion::new("fix it".to_owned(), edits, Applicability::MachineApplicable)
    }

    #[test]
    fn new_refuses_an_empty_message_before_any_edit_fault() {
        assert_eq!(
            Suggestion::new(String::new(), Vec::new(), Applicability::MaybeIncorrect),
            Err(SuggestionRefusal::EmptyMessage)
        );
        assert_eq!(
            Suggestion::new(
                String::new(),
                vec![at(0, 1, 2, "")],
                Applicability::HasPlaceholders,
            ),
            Err(SuggestionRefusal::EmptyMessage)
        );
    }

    #[test]
    fn new_refuses_a_suggestion_with_no_edit() {
        assert_eq!(suggestion(Vec::new()), Err(SuggestionRefusal::NoEdits));
    }

    #[test]
    fn new_names_the_first_adjacent_pair_out_of_order() {
        // Index 2 sorts before index 1; the adjacent break is (1, 2),
        // not the later non-adjacent inversion.
        let edits = vec![at(0, 0, 1, "a"), at(0, 4, 5, "b"), at(0, 2, 3, "c")];
        assert_eq!(
            suggestion(edits),
            Err(SuggestionRefusal::OutOfOrder {
                earlier: 1,
                later: 2
            })
        );
    }

    #[test]
    fn new_names_the_first_adjacent_overlapping_pair() {
        let edits = vec![at(0, 0, 4, "a"), at(0, 2, 3, "b"), at(0, 6, 7, "c")];
        assert_eq!(
            suggestion(edits),
            Err(SuggestionRefusal::Overlap {
                earlier: 0,
                later: 1
            })
        );
    }

    #[test]
    fn out_of_order_is_reported_before_overlap() {
        // Reversed and overlapping: the order break is the one named.
        let edits = vec![at(0, 2, 5, "a"), at(0, 0, 4, "b")];
        assert_eq!(
            suggestion(edits),
            Err(SuggestionRefusal::OutOfOrder {
                earlier: 0,
                later: 1
            })
        );
    }

    #[test]
    fn touching_edits_and_insertions_at_one_offset_are_admitted() {
        let touching = suggestion(vec![at(0, 0, 2, "a"), at(0, 2, 2, "b"), at(0, 2, 4, "c")])
            .expect("touching is not overlap");
        assert_eq!(touching.edits().len(), 3);
        let insertions = suggestion(vec![at(0, 3, 3, "A"), at(0, 3, 3, "B")])
            .expect("insertions at one offset stay in list order");
        assert_eq!(insertions.edits()[0].replacement, "A");
        assert_eq!(insertions.edits()[1].replacement, "B");
    }

    #[test]
    fn edits_in_distinct_sources_do_not_overlap() {
        let built = suggestion(vec![at(1, 0, 4, "a"), at(0, 0, 4, "b")]);
        assert_eq!(
            built,
            Err(SuggestionRefusal::OutOfOrder {
                earlier: 0,
                later: 1
            })
        );
        let ordered = suggestion(vec![at(0, 0, 4, "a"), at(1, 0, 4, "b")]).expect("ordered");
        assert_eq!(ordered.applicability(), Applicability::MachineApplicable);
        assert_eq!(ordered.message(), "fix it");
    }

    #[test]
    fn fits_agrees_with_slice_on_each_refusal() {
        let text = "aé\n";
        let source = Source::new(SourceId::new(0), text.to_owned()).expect("admits");
        let mut catalog = SourceSet::new();
        catalog
            .add("t.lp".to_owned(), text.to_owned())
            .expect("admits");
        // 'é' occupies bytes 1..3.
        let cases = [(0, 1), (1, 2), (0, 4), (4, 4), (1, 3)];
        for (start, end) in cases {
            let span = Span::new(ByteOffset::new(start), ByteOffset::new(end)).expect("ordered");
            let built = suggestion(vec![at(0, start, end, "z")]).expect("one edit");
            let fit = built.fits(&catalog);
            let slice = source.slice(span);
            assert!(
                matches!(
                    (&fit, &slice),
                    (Ok(()), Ok(_))
                        | (
                            Err(FitRefusal::OutOfBounds { edit: 0 }),
                            Err(SliceRefusal::OutOfBounds { .. }),
                        )
                        | (
                            Err(FitRefusal::NotCharBoundary { edit: 0 }),
                            Err(SliceRefusal::NotCharBoundary(_)),
                        )
                ),
                "fits {fit:?} disagreed with slice {slice:?} on {start}..{end}"
            );
        }
    }

    #[test]
    fn fits_names_an_unresolved_source() {
        let catalog = SourceSet::new();
        let built = suggestion(vec![at(3, 0, 0, "z")]).expect("one edit");
        assert_eq!(
            built.fits(&catalog),
            Err(FitRefusal::UnresolvedSource {
                edit: 0,
                source: SourceId::new(3),
            })
        );
    }

    #[test]
    fn fits_names_the_first_edit_that_fails() {
        let mut catalog = SourceSet::new();
        catalog
            .add("t.lp".to_owned(), "ab".to_owned())
            .expect("admits");
        let built = suggestion(vec![at(0, 0, 1, "z"), at(0, 1, 5, "y")]).expect("ordered");
        assert_eq!(
            built.fits(&catalog),
            Err(FitRefusal::OutOfBounds { edit: 1 })
        );
    }

    #[test]
    fn splice_applies_insertions_at_one_offset_in_list_order() {
        let edits = vec![at(0, 1, 1, "A"), at(0, 1, 1, "B")];
        assert_eq!(splice("xy", &edits), "xABy");
    }

    #[test]
    fn splice_of_a_misfit_edit_leaves_the_text() {
        assert_eq!(splice("ab", &[at(0, 0, 4, "z")]), "ab");
        assert_eq!(splice("aé", &[at(0, 1, 2, "z")]), "aé");
    }

    #[test]
    fn suggestion_refusal_displays_the_fixable_question() {
        assert_eq!(
            SuggestionRefusal::EmptyMessage.to_string(),
            "the suggestion message is empty; every view prints it"
        );
        assert_eq!(
            FitRefusal::OutOfBounds { edit: 2 }.to_string(),
            "edit 2's span ends past the text"
        );
        let _: &dyn std::error::Error = &SuggestionRefusal::NoEdits;
        let _: &dyn std::error::Error = &FitRefusal::NotCharBoundary { edit: 0 };
    }

    fn forward(text: &str, edits: &[Edit]) -> String {
        let mut out = text.to_owned();
        let mut shift: i128 = 0;
        for edit in edits {
            let start = i128::from(edit.location.span.start().get()) + shift;
            let end = i128::from(edit.location.span.end().get()) + shift;
            let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
                return out;
            };
            if end > out.len() || !out.is_char_boundary(start) || !out.is_char_boundary(end) {
                return out;
            }
            let removed = i128::try_from(end - start).unwrap_or(0);
            let added = i128::try_from(edit.replacement.len()).unwrap_or(i128::MAX);
            out.replace_range(start..end, &edit.replacement);
            shift += added - removed;
        }
        out
    }

    proptest::proptest! {
        /// Reverse splicing equals applying each edit from the front
        /// with the offset adjusted (base.md §6.6).
        #[test]
        fn splice_matches_applying_from_the_front(text in "[a-z\\n]{0,24}") {
            let mut edits = Vec::new();
            let mut cursor = 0u32;
            for (index, _) in text.as_bytes().chunks(3).enumerate() {
                if cursor >= text.len() as u32 {
                    break;
                }
                let end = (cursor + 1).min(text.len() as u32);
                if text.is_char_boundary(cursor as usize) && text.is_char_boundary(end as usize) {
                    let replacement = if index % 2 == 0 { "Z" } else { "" };
                    edits.push(at(0, cursor, end, replacement));
                }
                cursor = end.saturating_add(1);
            }
            proptest::prop_assert_eq!(splice(&text, &edits), forward(&text, &edits));
        }
    }
}

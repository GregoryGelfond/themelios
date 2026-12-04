//! Views: pure derivations over `(&Diagnostic, &impl Sources)`
//! (docs/design/base.md §7) — plain functions over the public model,
//! whose one polymorphism is over the environment, the `Sources` trait.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

use crate::diagnostic::{
    Applicability, Diagnostic, DiagnosticId, Edit, FitRefusal, Label, Severity, Suggestion,
};
use crate::line::{ColumnEncoding, LineCol, LineIndex, OffsetOutOfBounds, PositionRefusal};
use crate::source::{NotCharBoundary, Resolution, SourceFacet, SourceId, Sources, Verdict};
use crate::span::{ByteOffset, Location};
use crate::suggestion::splice;

/// The human rendering: total and deterministic, with zero options —
/// one canonical output, which is what a reviewable golden corpus
/// requires; color and width knobs are named view evolution, not v1
/// surface (base.md §7.1).
///
/// Degradation is honest and maximal (base.md §3.3, §7.1): an
/// unresolvable id, a completeness breach, and a label that does not
/// fit its resolved text each render a named inline placeholder while
/// every coherent label still renders. Total — nothing panics,
/// nothing is silently dropped; O(rendered size), flat iteration.
pub fn human(diagnostic: &Diagnostic, sources: &impl Sources) -> String {
    Human {
        diagnostic,
        sources,
    }
    .to_string()
}

/// The human rendering as a `Display` value: `human` is its
/// `to_string`. Every row is written through the formatter with `?` —
/// the standard library's own way to build text, the sink's
/// fallibility honest in every signature and the infallible `String`
/// case discharged by std, not here. Private: `Display` on the public
/// surface is reserved for the refusals and the two identity
/// renderings (base.md §8.5).
struct Human<'a, S: Sources> {
    diagnostic: &'a Diagnostic,
    sources: &'a S,
}

/// The unit the human view lays columns out in: code points, so a
/// caret sits under the character it names (base.md §7.1). Named once
/// — `place_labels` positions in it and `line_extent` counts in it.
const HUMAN_COLUMNS: ColumnEncoding = ColumnEncoding::CodePoints;

/// A label's role in its diagnostic (base.md §6.4): the required
/// primary, or one of the secondary set — the distinction the underline
/// marker and the header anchor read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Primary,
    Secondary,
}

impl<S: Sources> fmt::Display for Human<'_, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let diagnostic = self.diagnostic;
        writeln!(
            f,
            "{}[{}]: {}",
            diagnostic.severity(),
            diagnostic.id(),
            diagnostic.message()
        )?;
        // One pass groups the labels by source — O(labels · log sources),
        // within the stated O(rendered size) (base.md §7.1, §9) — with
        // the primary inserted at its position in its own block, marked.
        // The primary's source renders first, then every other touched
        // source in identity order.
        let mut blocks: BTreeMap<SourceId, Vec<(&Label, Role)>> = BTreeMap::new();
        for label in diagnostic.secondary() {
            blocks
                .entry(label.location.source)
                .or_default()
                .push((label, Role::Secondary));
        }
        let primary = diagnostic.primary();
        let mut own_block = blocks.remove(&primary.location.source).unwrap_or_default();
        let at = own_block.partition_point(|(label, _)| *label < primary);
        own_block.insert(at, (primary, Role::Primary));
        render_block(f, primary.location.source, &own_block, self.sources)?;
        for (&source, labels) in &blocks {
            render_block(f, source, labels, self.sources)?;
        }
        for note in diagnostic.notes() {
            writeln!(f, "  = note: {note}")?;
        }
        for help in diagnostic.helps() {
            writeln!(f, "  = help: {help}")?;
        }
        for suggestion in diagnostic.suggestions() {
            render_suggestion(
                f,
                suggestion,
                diagnostic.primary().location.source,
                self.sources,
            )?;
        }
        Ok(())
    }
}

/// One label the block can render: both span ends positioned.
struct Fitting<'a> {
    label: &'a Label,
    role: Role,
    start: LineCol,
    /// End position, with an end falling at column 0 of a later line
    /// pulled back so a span covering a terminator underlines its own
    /// line, not the next one's zero columns.
    end: LineCol,
}

/// A label the block cannot place: one span end refused positioning.
type Misfit<'a> = (&'a Label, PositionRefusal);

/// One source's snippet block: the header, then the labeled lines
/// with their underlines, then the labels that did not fit. Every
/// degradation renders a named placeholder (base.md §7.1).
fn render_block(
    f: &mut fmt::Formatter<'_>,
    source: SourceId,
    labels: &[(&Label, Role)],
    sources: &impl Sources,
) -> fmt::Result {
    let resolution = Resolution::of(sources, source);
    if resolution.is_unknown() {
        return writeln!(f, " --> <source {}: unresolved>", source.get());
    }
    // A partial resolution is a completeness breach (base.md §3.4); the
    // placeholder names the missing facet, and every coherent part
    // still renders: a missing name still gets its snippet.
    let display = match resolution.name {
        Some(name) => name.to_owned(),
        None => format!(
            "<source {}: missing {}>",
            source.get(),
            SourceFacet::Name.word()
        ),
    };
    let Some((text, index)) = resolution.text.zip(resolution.index) else {
        writeln!(f, " --> {display}")?;
        // The first facet lacking past the name, in the law's order,
        // names the breach in one gutter row.
        if let Some(facet) = resolution
            .missing()
            .find(|facet| *facet != SourceFacet::Name)
        {
            writeln!(f, "  | <source {}: missing {}>", source.get(), facet.word())?;
        }
        return Ok(());
    };

    let (fitting, misfits) = place_labels(index, text, labels);

    // Header coordinates: the primary if it fits, else the first
    // fitting label, else none.
    let anchor = fitting
        .iter()
        .find(|fit| fit.role == Role::Primary)
        .or_else(|| fitting.first());
    match anchor {
        Some(fit) => writeln!(
            f,
            " --> {display}:{}:{}",
            fit.start.line + 1,
            fit.start.col + 1
        )?,
        None => writeln!(f, " --> {display}")?,
    }

    // Only labeled lines render; `..` marks an elision. One pass
    // maps each rendered line to the labels touching it, in position
    // order, so the walk below is flat — O(rendered rows), the
    // stated cost (base.md §7.1, §9) — instead of scanning every
    // label per line.
    let mut rows: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (fit_index, fit) in fitting.iter().enumerate() {
        for line in fit.start.line..=fit.end.line {
            rows.entry(line).or_default().push(fit_index);
        }
    }
    let width = rows
        .keys()
        .next_back()
        .map_or(1, |last| (last + 1).to_string().len());
    let pad = " ".repeat(width);
    writeln!(f, "{pad} |")?;

    let mut previous: Option<u32> = None;
    for (&line, touching) in &rows {
        if let Some(previous) = previous
            && line != previous + 1
        {
            writeln!(f, "{pad}..")?;
        }
        previous = Some(line);
        render_line(f, index, text, line, width)?;
        for &fit_index in touching {
            render_underline(f, &fitting[fit_index], index, text, line, &pad)?;
        }
    }
    for (label, refusal) in misfits {
        let span = label.location.span;
        // Worded here rather than through the refusal's Display: the
        // placeholder's words are the golden corpus's, held apart from
        // refusal Display texts, which are presentation and may move
        // (base.md §8.5).
        let reason = match refusal {
            PositionRefusal::OutOfBounds(oob) => {
                format!("the text ends at byte {}", oob.max.get())
            }
            PositionRefusal::NotCharBoundary(ncb) => {
                format!("byte {} splits a character", ncb.offset.get())
            }
        };
        writeln!(
            f,
            "{pad} | <label {}..{} does not fit source {}: {reason}>",
            span.start().get(),
            span.end().get(),
            source.get()
        )?;
    }
    Ok(())
}

/// Positions both ends of every label against the resolved index, in
/// code points; a label whose end refuses positioning is a misfit,
/// reported rather than dropped.
fn place_labels<'a>(
    index: &LineIndex,
    text: &str,
    labels: &[(&'a Label, Role)],
) -> (Vec<Fitting<'a>>, Vec<Misfit<'a>>) {
    let mut fitting = Vec::new();
    let mut misfits = Vec::new();
    for &(label, role) in labels {
        let span = label.location.span;
        match (
            index.position(span.start(), HUMAN_COLUMNS),
            index.position(span.end(), HUMAN_COLUMNS),
        ) {
            (Ok(start), Ok(mut end)) => {
                if end.line > start.line && end.col == 0 {
                    end.line -= 1;
                    end.col = line_extent(index, text, end.line);
                }
                fitting.push(Fitting {
                    label,
                    role,
                    start,
                    end,
                });
            }
            (Err(refusal), _) | (_, Err(refusal)) => {
                misfits.push((label, refusal));
            }
        }
    }
    (fitting, misfits)
}

/// One gutter row with the line's content, fetched fallibly: a
/// coherence-breaching catalog may hand an index that disagrees with
/// its text; trusted never means panic-licensed (base.md §3.4, §7.1).
fn render_line(
    f: &mut fmt::Formatter<'_>,
    index: &LineIndex,
    text: &str,
    line: u32,
    width: usize,
) -> fmt::Result {
    let content = index
        .line_span(line)
        .ok()
        .and_then(|span| text.get(span.start().get() as usize..span.end().get() as usize))
        .unwrap_or("<line does not fit the resolved text>");
    let number = line + 1;
    writeln!(f, "{number:>width$} | {content}")
}

/// One label's underline on one line it touches: `^` for the primary,
/// `-` for a secondary, covering the label's overlap with the line's
/// content — clamped, with a minimum width of one on the label's anchor
/// line and on its last touched line, so an empty last line still
/// carries the row the message follows: nothing is silently dropped
/// (base.md §7.1).
fn render_underline(
    f: &mut fmt::Formatter<'_>,
    fit: &Fitting<'_>,
    index: &LineIndex,
    text: &str,
    line: u32,
    pad: &str,
) -> fmt::Result {
    let extent = line_extent(index, text, line);
    let from = if line == fit.start.line {
        fit.start.col
    } else {
        0
    };
    let to = if line == fit.end.line {
        fit.end.col.min(extent)
    } else {
        extent
    };
    let anchored = line == fit.start.line || line == fit.end.line;
    let width_cols = to.saturating_sub(from);
    if width_cols == 0 && !anchored {
        return Ok(());
    }
    let marker = match fit.role {
        Role::Primary => '^',
        Role::Secondary => '-',
    };
    let underline = marker.to_string().repeat(width_cols.max(1) as usize);
    write!(f, "{pad} | {}{underline}", " ".repeat(from as usize))?;
    if line == fit.end.line
        && let Some(message) = &fit.label.message
    {
        write!(f, " {message}")?;
    }
    writeln!(f)
}

/// A line's content extent in `HUMAN_COLUMNS` — `chars()` counts code
/// points — taken from the rendered content rather than the index, so
/// an underline never outruns what the row shows; fallibly: zero when
/// the index and text disagree (the coherence trust boundary).
fn line_extent(index: &LineIndex, text: &str, line: u32) -> u32 {
    index
        .line_span(line)
        .ok()
        .and_then(|span| text.get(span.start().get() as usize..span.end().get() as usize))
        // The cast cannot truncate: the content is a slice of one line
        // of an admitted text, at most Source::MAX_LEN bytes, and a
        // character count never exceeds a byte count.
        .map_or(0, |content| content.chars().count() as u32)
}

/// The editor-protocol payload as a typed value. Serialization is the
/// consumer's step: this crate ships shapes, not bytes (base.md §7.2).
///
/// A typed intermediate shape at the last typed point before bytes —
/// bytes here would mean a serializer the zero-dependency closure
/// forecloses. What keeps this from becoming a second model: exactly
/// one pure function produces it, nothing in this crate holds it, it
/// mirrors the protocol's categories, and nothing maintains it — every
/// instance is a fresh derivation. base.md §7.2 carries the argument.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EditorDiagnostic {
    /// The primary label's source.
    pub source: SourceId,
    /// The primary label's range.
    pub range: EditorRange,
    /// The encoding every range in this payload was derived under —
    /// the view records the derivation it ran, so the payload is
    /// self-describing when stored, compared, or forwarded.
    pub encoding: ColumnEncoding,
    /// The model's typed severity; the protocol mapping (`Note` to
    /// the information class) is the JSON layer's documented step.
    pub severity: Severity,
    /// Typed identity; the `namespace::name` string is the consumer's
    /// serialization step, via `Display`.
    pub code: DiagnosticId,
    /// The headline, then notes and helps folded as `note:` and
    /// `help:` lines — the protocol convention. A suggestion's message
    /// is not folded in; it travels as `EditorFix::title`.
    pub message: String,
    /// The secondary labels, linearized in position order — a view
    /// linearizes (base.md §8.4).
    pub related: Vec<EditorRelated>,
    /// Suggested fixes, in emission order. Empty when the diagnostic
    /// carries none.
    pub fixes: Vec<EditorFix>,
}

/// One suggested fix in the editor payload (base.md §7.2). The
/// suggestion's message is the title; applicability is typed so the
/// consumer decides whether to apply it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EditorFix {
    /// The suggestion's message.
    pub title: String,
    /// How far a tool may trust the fix.
    pub applicability: Applicability,
    /// The edits, in list order.
    pub edits: Vec<EditorEdit>,
}

/// One edit in an editor fix: a source, a range, and the replacement
/// text (base.md §7.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EditorEdit {
    /// The edit's source.
    pub source: SourceId,
    /// The edit's range, in the payload's encoding.
    pub range: EditorRange,
    /// The text the range becomes. Empty deletes.
    pub new_text: String,
}

/// A protocol range: two zero-based coordinates in the payload's
/// stated encoding (base.md §7.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EditorRange {
    /// Where the range begins.
    pub start: LineCol,
    /// Where the range ends, exclusive.
    pub end: LineCol,
}

/// One related location in the payload (base.md §7.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EditorRelated {
    /// The related label's source.
    pub source: SourceId,
    /// The related label's range.
    pub range: EditorRange,
    /// The label's message, or the diagnostic's headline when the
    /// label carries none — the location still ships.
    pub message: String,
}

/// Why `view::editor` refused: each refusal names its locus — the
/// question the caller can fix (base.md §7.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditorRefusal {
    /// The catalog resolves nothing for this id.
    UnknownSource {
        /// The unresolved id.
        id: SourceId,
    },
    /// The catalog breached the completeness law: it resolved this id
    /// partially, and this is the facet the view lacked.
    IncompleteSource {
        /// The partially resolved id.
        id: SourceId,
        /// The first missing facet, in name, text, index order.
        missing: SourceFacet,
    },
    /// A position query failed; `at` is the location under conversion
    /// — a label or an edit — so the caller need not replay the
    /// iteration.
    Position {
        /// The location under conversion.
        at: Location,
        /// What the line index refused.
        refusal: PositionRefusal,
    },
}

impl fmt::Display for EditorRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditorRefusal::UnknownSource { id } => {
                write!(f, "source {} resolves nothing in the catalog", id.get())
            }
            EditorRefusal::IncompleteSource { id, missing } => {
                write!(
                    f,
                    "source {} resolved partially: missing {}",
                    id.get(),
                    missing.word()
                )
            }
            EditorRefusal::Position { at, refusal } => write!(
                f,
                "a position query failed at source {} bytes {}..{}: {}",
                at.source.get(),
                at.span.start().get(),
                at.span.end().get(),
                refusal
            ),
        }
    }
}

// The refusal is the condition itself (base.md §3.2): `Position`'s
// Display already states the position refusal it carries, so it
// reports no `source()` and a host's error chain says it once.
impl std::error::Error for EditorRefusal {}

/// The editor view: refuses rather than fabricate — a protocol
/// payload with invented ranges is worse than no payload. Refuses
/// `EditorRefusal`, the primary first, then secondaries in position
/// order; O(labels · log) via the resolved line index (base.md §7.2,
/// §9).
pub fn editor(
    diagnostic: &Diagnostic,
    sources: &impl Sources,
    encoding: ColumnEncoding,
) -> Result<EditorDiagnostic, EditorRefusal> {
    let primary = diagnostic.primary();
    let index = resolve_complete(sources, primary.location.source)?;
    let range = range_of(index, primary.location, encoding)?;
    let mut message = diagnostic.message().to_owned();
    for note in diagnostic.notes() {
        message.push_str("\nnote: ");
        message.push_str(note);
    }
    for help in diagnostic.helps() {
        message.push_str("\nhelp: ");
        message.push_str(help);
    }
    let mut related = Vec::new();
    for label in diagnostic.secondary() {
        let index = resolve_complete(sources, label.location.source)?;
        let range = range_of(index, label.location, encoding)?;
        related.push(EditorRelated {
            source: label.location.source,
            range,
            message: label
                .message
                .clone()
                .unwrap_or_else(|| diagnostic.message().to_owned()),
        });
    }
    let mut fixes = Vec::new();
    for suggestion in diagnostic.suggestions() {
        fixes.push(editor_fix(suggestion, sources, encoding)?);
    }
    Ok(EditorDiagnostic {
        source: primary.location.source,
        range,
        encoding,
        severity: diagnostic.severity(),
        code: diagnostic.id(),
        message,
        related,
        fixes,
    })
}

/// One suggestion as an editor fix. `fits` runs first; a refusal
/// becomes the same `EditorRefusal` a label at that location would
/// draw, and the message stays out of the payload's folded text
/// (base.md §7.2).
fn editor_fix(
    suggestion: &Suggestion,
    sources: &impl Sources,
    encoding: ColumnEncoding,
) -> Result<EditorFix, EditorRefusal> {
    if let Err(refusal) = suggestion.fits(sources) {
        return Err(editor_fit_refusal(suggestion, refusal, sources, encoding));
    }
    let mut edits = Vec::new();
    for edit in suggestion.edits() {
        let index = resolve_complete(sources, edit.location.source)?;
        edits.push(EditorEdit {
            source: edit.location.source,
            range: range_of(index, edit.location, encoding)?,
            new_text: edit.replacement.clone(),
        });
    }
    Ok(EditorFix {
        title: suggestion.message().to_owned(),
        applicability: suggestion.applicability(),
        edits,
    })
}

/// A suggestion that does not fit, as an editor refusal. Unresolved
/// text is the catalog's verdict; a span the text rejects is the
/// position query on that location (base.md §7.2).
fn editor_fit_refusal(
    suggestion: &Suggestion,
    refusal: FitRefusal,
    sources: &impl Sources,
    encoding: ColumnEncoding,
) -> EditorRefusal {
    match refusal {
        FitRefusal::UnresolvedSource { source, .. } => match Resolution::of(sources, source)
            .verdict()
        {
            Verdict::Partial(missing) => EditorRefusal::IncompleteSource {
                id: source,
                missing,
            },
            Verdict::Unknown | Verdict::Complete(_) => EditorRefusal::UnknownSource { id: source },
        },
        FitRefusal::OutOfBounds { edit } | FitRefusal::NotCharBoundary { edit } => {
            let location = suggestion.edits()[edit].location;
            match resolve_complete(sources, location.source) {
                Err(refusal) => refusal,
                Ok(index) => match range_of(index, location, encoding) {
                    Err(refusal) => refusal,
                    Ok(_) => EditorRefusal::Position {
                        at: location,
                        refusal: text_position_refusal(
                            sources.text(location.source).unwrap_or(""),
                            location,
                        ),
                    },
                },
            }
        }
    }
}

/// The position refusal the text itself would give, when the line
/// index admits an offset the text does not. A coherent catalog never
/// reaches this: its index and its text are one source.
fn text_position_refusal(text: &str, location: Location) -> PositionRefusal {
    let span = location.span;
    let start = span.start().get() as usize;
    let end = span.end().get() as usize;
    if end > text.len() || start > text.len() {
        let max = u32::try_from(text.len()).unwrap_or(u32::MAX);
        PositionRefusal::OutOfBounds(OffsetOutOfBounds {
            offset: span.end(),
            max: ByteOffset::new(max),
        })
    } else {
        let offset = if text.is_char_boundary(start) {
            span.end()
        } else {
            span.start()
        };
        PositionRefusal::NotCharBoundary(NotCharBoundary { offset })
    }
}

/// Resolution under the completeness law: all three facets or a named
/// refusal.
fn resolve_complete(sources: &impl Sources, id: SourceId) -> Result<&LineIndex, EditorRefusal> {
    match Resolution::of(sources, id).verdict() {
        Verdict::Unknown => Err(EditorRefusal::UnknownSource { id }),
        Verdict::Partial(missing) => Err(EditorRefusal::IncompleteSource { id, missing }),
        Verdict::Complete(index) => Ok(index),
    }
}

/// Both span ends positioned under the stated encoding, the refusal
/// carrying the label's location as its locus.
fn range_of(
    index: &LineIndex,
    location: Location,
    encoding: ColumnEncoding,
) -> Result<EditorRange, EditorRefusal> {
    let position = |offset| {
        index
            .position(offset, encoding)
            .map_err(|refusal| EditorRefusal::Position {
                at: location,
                refusal,
            })
    };
    Ok(EditorRange {
        start: position(location.span.start())?,
        end: position(location.span.end())?,
    })
}

/// One deterministic order for batches: source, then primary span,
/// then severity (worst first), then identity, then full structural
/// comparison as the final tiebreak (base.md §7.4).
///
/// Defined once because every batch consumer needs one — the golden
/// corpus first among them — and each inventing its own would
/// diverge. A free function deliberately, not an `Ord` impl: an `Ord`
/// impl would claim *the* natural order of diagnostics, and there is
/// none — this is one batch derivation among possible ones, and
/// ordering a batch for consumption is itself a linearization
/// (base.md §8.4). Total; `Equal` exactly on structural equality;
/// O(structure).
pub fn canonical_order(a: &Diagnostic, b: &Diagnostic) -> Ordering {
    (a.primary().location.source)
        .cmp(&b.primary().location.source)
        .then_with(|| a.primary().location.span.cmp(&b.primary().location.span))
        .then_with(|| b.severity().cmp(&a.severity()))
        .then_with(|| a.id().cmp(&b.id()))
        .then_with(|| a.message().cmp(b.message()))
        .then_with(|| a.primary().message.cmp(&b.primary().message))
        .then_with(|| a.secondary().iter().cmp(b.secondary().iter()))
        .then_with(|| a.notes().cmp(b.notes()))
        .then_with(|| a.helps().cmp(b.helps()))
        .then_with(|| a.suggestions().cmp(b.suggestions()))
}

/// One suggestion after the plain helps: its message as a `help:`
/// line, then the changed lines, or a named placeholder when an edit
/// does not fit (base.md §7.1). Applicability is not printed.
fn render_suggestion(
    f: &mut fmt::Formatter<'_>,
    suggestion: &Suggestion,
    primary: SourceId,
    sources: &impl Sources,
) -> fmt::Result {
    writeln!(f, "  = help: {}", suggestion.message())?;
    match suggestion.fits(sources) {
        Err(refusal) => {
            writeln!(f, "  |")?;
            writeln!(f, "  | {}", fit_placeholder(suggestion, refusal, sources))
        }
        Ok(()) => render_diff(f, suggestion, primary, sources),
    }
}

/// The inline placeholder for one `FitRefusal`. The words are the
/// golden corpus's, held apart from the refusal's Display
/// (base.md §7.1, §8.5).
fn fit_placeholder(suggestion: &Suggestion, refusal: FitRefusal, sources: &impl Sources) -> String {
    match refusal {
        FitRefusal::UnresolvedSource { edit, source } => {
            format!("<edit {edit}: source {} unresolved>", source.get())
        }
        FitRefusal::OutOfBounds { edit } => {
            let source = suggestion.edits()[edit].location.source;
            let end = sources.text(source).map_or(0, str::len);
            format!(
                "<edit {edit} does not fit source {}: the text ends at byte {end}>",
                source.get()
            )
        }
        FitRefusal::NotCharBoundary { edit } => {
            let location = suggestion.edits()[edit].location;
            let text = sources.text(location.source).unwrap_or("");
            let start = location.span.start().get() as usize;
            let offset = if start > text.len() || !text.is_char_boundary(start) {
                location.span.start().get()
            } else {
                location.span.end().get()
            };
            format!(
                "<edit {edit} does not fit source {}: byte {offset} splits a character>",
                location.source.get()
            )
        }
    }
}

/// The changed lines of a suggestion that fits. One block per source.
/// A single source matching the primary has no file header; any other
/// shape names the file, as the snippet view does (base.md §7.1).
fn render_diff(
    f: &mut fmt::Formatter<'_>,
    suggestion: &Suggestion,
    primary: SourceId,
    sources: &impl Sources,
) -> fmt::Result {
    let groups = edit_groups(suggestion.edits());
    let show_header = groups.len() != 1 || groups[0].0 != primary;
    let mut blocks = Vec::new();
    for (source, edits) in &groups {
        match diff_block(*source, edits, sources) {
            Ok(block) => blocks.push((*source, block)),
            Err(placeholder) => {
                writeln!(f, "  |")?;
                return writeln!(f, "  | {placeholder}");
            }
        }
    }
    let width = blocks
        .iter()
        .flat_map(|(_, lines)| lines.iter().map(|line| line.number))
        .max()
        .map_or(1, |number| number.to_string().len());
    let pad = " ".repeat(width);
    for (source, lines) in blocks {
        if lines.is_empty() {
            continue;
        }
        if show_header {
            writeln!(f, " --> {}", source_display(sources, source))?;
        }
        writeln!(f, "{pad} |")?;
        let mut previous: Option<u32> = None;
        for line in lines {
            if let Some(previous) = previous
                && line.anchor > previous + 1
            {
                writeln!(f, "{pad}..")?;
            }
            previous = Some(line.anchor);
            writeln!(f, "{:>width$} {} {}", line.number, line.sign, line.content)?;
        }
    }
    Ok(())
}

/// One rendered diff row. `anchor` is the old line the row belongs
/// to, so elision can see a gap; `number` is the printed line.
struct DiffRow {
    anchor: u32,
    number: u32,
    sign: char,
    content: String,
}

/// The rows of one source, or a placeholder when the line index does
/// not agree with the text `fits` accepted.
fn diff_block(
    source: SourceId,
    edits: &[&Edit],
    sources: &impl Sources,
) -> Result<Vec<DiffRow>, String> {
    let Some(text) = sources.text(source) else {
        return Err(format!("<edit 0: source {} unresolved>", source.get()));
    };
    let Some(index) = sources.line_index(source) else {
        return Err(format!(
            "<edit 0 does not fit source {}: the line index is missing>",
            source.get()
        ));
    };
    let owned: Vec<Edit> = edits.iter().map(|edit| (*edit).clone()).collect();
    let new_text = splice(text, &owned);
    let mut hunks: Vec<(u32, u32)> = Vec::new();
    for edit in edits {
        let Some((start, end)) = touched_lines(index, text, edit) else {
            return Err(format!(
                "<edit 0 does not fit source {}: the line index disagrees with the text>",
                source.get()
            ));
        };
        if let Some(last) = hunks.last_mut()
            && start <= last.1.saturating_add(1)
        {
            last.1 = last.1.max(end);
        } else {
            hunks.push((start, end));
        }
    }
    let mut rows = Vec::new();
    let mut line_shift: i128 = 0;
    for (first, last) in hunks {
        let (hunk, next_shift) = hunk_rows(&Hunk {
            text,
            new_text: &new_text,
            index,
            edits: &owned,
            first,
            last,
            line_shift,
            source,
        })?;
        rows.extend(hunk);
        line_shift = next_shift;
    }
    Ok(rows)
}

/// One contiguous line range of a diff, with the texts it reads.
#[derive(Clone, Copy)]
struct Hunk<'a> {
    text: &'a str,
    new_text: &'a str,
    index: &'a LineIndex,
    edits: &'a [Edit],
    first: u32,
    last: u32,
    line_shift: i128,
    source: SourceId,
}

/// The changed rows of one contiguous line range, and the line-number
/// shift the next hunk inherits.
fn hunk_rows(hunk: &Hunk<'_>) -> Result<(Vec<DiffRow>, i128), String> {
    let Hunk {
        text,
        new_text,
        index,
        edits,
        first,
        last,
        line_shift,
        source,
    } = *hunk;
    let start_span = index
        .line_span(first)
        .map_err(|_| index_disagrees(source))?;
    let end_span = index.line_span(last).map_err(|_| index_disagrees(source))?;
    let old_start = start_span.start().get() as usize;
    let old_end = end_span.end().get() as usize;
    let old_window = text
        .get(old_start..old_end)
        .ok_or_else(|| index_disagrees(source))?;
    let new_window = new_text
        .get(mapped_start(old_start, edits)..mapped_end(old_end, edits))
        .ok_or_else(|| index_disagrees(source))?;
    let old_lines: Vec<&str> = old_window.split('\n').collect();
    let new_lines: Vec<&str> = new_window.split('\n').collect();
    let mut prefix = 0;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old_lines.len() - prefix
        && suffix < new_lines.len() - prefix
        && old_lines[old_lines.len() - 1 - suffix] == new_lines[new_lines.len() - 1 - suffix]
    {
        suffix += 1;
    }
    let prefix_lines = u32::try_from(prefix).map_err(|_| index_disagrees(source))?;
    let old_base = first + 1 + prefix_lines;
    let new_base =
        u32::try_from(i128::from(old_base) + line_shift).map_err(|_| index_disagrees(source))?;
    if new_base == 0 {
        return Err(index_disagrees(source));
    }
    let anchor = first + 1;
    let mut rows = Vec::new();
    push_side(&mut rows, &old_lines, prefix, suffix, anchor, old_base, '-');
    push_side(&mut rows, &new_lines, prefix, suffix, anchor, new_base, '+');
    let next_shift = line_shift + widened(new_lines.len()) - widened(old_lines.len());
    Ok((rows, next_shift))
}

fn push_side(
    rows: &mut Vec<DiffRow>,
    lines: &[&str],
    prefix: usize,
    suffix: usize,
    anchor: u32,
    base: u32,
    sign: char,
) {
    for (offset, content) in lines
        .iter()
        .enumerate()
        .take(lines.len() - suffix)
        .skip(prefix)
    {
        let Some(delta) = u32::try_from(offset - prefix).ok() else {
            continue;
        };
        rows.push(DiffRow {
            anchor,
            number: base + delta,
            sign,
            content: (*content).to_owned(),
        });
    }
}

fn widened(len: usize) -> i128 {
    i128::try_from(len).unwrap_or(i128::MAX)
}

fn index_disagrees(source: SourceId) -> String {
    format!(
        "<edit 0 does not fit source {}: the line index disagrees with the text>",
        source.get()
    )
}

/// Consecutive edits of one source, in list order. The list is sorted,
/// so one pass groups it.
fn edit_groups(edits: &[Edit]) -> Vec<(SourceId, Vec<&Edit>)> {
    let mut groups: Vec<(SourceId, Vec<&Edit>)> = Vec::new();
    for edit in edits {
        if let Some(last) = groups.last_mut()
            && last.0 == edit.location.source
        {
            last.1.push(edit);
        } else {
            groups.push((edit.location.source, vec![edit]));
        }
    }
    groups
}

/// The lines an edit touches. An empty span touches the line of its
/// offset. A span whose last byte is a newline also touches the
/// following line, because deleting that newline joins it.
fn touched_lines(index: &LineIndex, text: &str, edit: &Edit) -> Option<(u32, u32)> {
    let span = edit.location.span;
    let start = index.position(span.start(), HUMAN_COLUMNS).ok()?.line;
    let mut end = if span.is_empty() {
        start
    } else {
        let last = ByteOffset::new(span.end().get() - 1);
        index.position(last, HUMAN_COLUMNS).ok()?.line
    };
    if !span.is_empty() {
        let last = span.end().get() as usize - 1;
        if text.as_bytes().get(last) == Some(&b'\n') {
            let next = end.saturating_add(1);
            if next < index.line_count() {
                end = next;
            }
        }
    }
    Some((start, end))
}

/// Where the start of a hunk lands. An insertion exactly at the start
/// stays inside the hunk, so it does not shift this edge; a deletion
/// or replacement that ends there is before the hunk and does.
fn mapped_start(offset: usize, edits: &[Edit]) -> usize {
    mapped(offset, edits, false)
}

/// Where the end of a hunk lands. An insertion exactly at the end is
/// on the last line of the hunk, so this edge moves past it.
fn mapped_end(offset: usize, edits: &[Edit]) -> usize {
    mapped(offset, edits, true)
}

fn mapped(offset: usize, edits: &[Edit], include_insertion_at_offset: bool) -> usize {
    let Ok(offset) = i128::try_from(offset) else {
        return 0;
    };
    let mut shift: i128 = 0;
    for edit in edits {
        let start = i128::from(edit.location.span.start().get());
        let end = i128::from(edit.location.span.end().get());
        let insertion_at_edge = start == end && end == offset;
        let before = end < offset || (end == offset && start < end);
        if before || (include_insertion_at_offset && insertion_at_edge) {
            let added = i128::try_from(edit.replacement.len()).unwrap_or(i128::MAX);
            shift += added - (end - start);
        }
    }
    usize::try_from(offset + shift).unwrap_or(0)
}

/// The snippet header's display name: the catalog's name, or a
/// placeholder naming the missing facet (base.md §7.1).
fn source_display(sources: &impl Sources, source: SourceId) -> String {
    match sources.name(source) {
        Some(name) => name.to_owned(),
        None => format!(
            "<source {}: missing {}>",
            source.get(),
            SourceFacet::Name.word()
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::*;
    use crate::diagnostic::{
        Applicability, Diagnostic, DiagnosticId, Edit, Label, Severity, Suggestion,
    };
    use crate::line::{ColumnEncoding, LineCol, PositionRefusal};
    use crate::source::{NotCharBoundary, SourceFacet, SourceId, SourceSet};
    use crate::span::{ByteOffset, Location, Span};

    const UNEXPECTED: DiagnosticId = DiagnosticId::new("syntax", "unexpected-token");
    const OTHER: DiagnosticId = DiagnosticId::new("program", "unknown-name");

    // Fixtures, in the order the tests below use them.

    fn rendering_of(text: &str, primary: Label, secondaries: &[Label]) -> String {
        let mut catalog = SourceSet::new();
        catalog
            .add("demo.lp".to_owned(), text.to_owned())
            .expect("small text admits");
        let mut diagnostic = Diagnostic::new(UNEXPECTED, Severity::Error, "m".to_owned(), primary)
            .expect("non-empty headline");
        for secondary in secondaries {
            diagnostic = diagnostic.with_secondary(secondary.clone());
        }
        human(&diagnostic, &catalog)
    }

    fn label_in_first_source(start: u32, end: u32) -> Label {
        Label {
            location: Location {
                source: SourceId::new(0),
                span: Span::new(ByteOffset::new(start), ByteOffset::new(end))
                    .expect("ordered endpoints"),
            },
            message: None,
        }
    }

    fn editor_fixture() -> (SourceSet, crate::source::SourceId, Diagnostic) {
        let mut catalog = SourceSet::new();
        let file = catalog
            .add("demo.lp".to_owned(), "p(a).\nq(é) :- r(é)\n".to_owned())
            .expect("small text admits");
        // Line 2 starts at byte 6: q=6 (=7 é=8..10 )=10 ␣=11 :=12
        // -=13 ␣=14 r=15 (=16 é=17..19 )=19; "r(é)" is bytes 15..20.
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "expected `.` after the rule body".to_owned(),
            Label {
                location: Location {
                    source: file,
                    span: Span::new(ByteOffset::new(15), ByteOffset::new(20))
                        .expect("ordered endpoints"),
                },
                message: Some("dropped by this projection".to_owned()),
            },
        )
        .expect("non-empty headline")
        .with_secondary(Label {
            location: Location {
                source: file,
                span: Span::new(ByteOffset::new(6), ByteOffset::new(10))
                    .expect("ordered endpoints"),
            },
            message: None,
        })
        .with_note("a note".to_owned())
        .with_help("a help".to_owned());
        (catalog, file, diagnostic)
    }

    fn diagnostic_at(source: u32, start: u32, severity: Severity, id: DiagnosticId) -> Diagnostic {
        Diagnostic::new(
            id,
            severity,
            "m".to_owned(),
            Label {
                location: Location {
                    source: SourceId::new(source),
                    span: Span::new(ByteOffset::new(start), ByteOffset::new(start + 1))
                        .expect("ordered endpoints"),
                },
                message: None,
            },
        )
        .expect("non-empty headline")
    }

    // The human view (base.md §7.1).

    #[test]
    fn the_single_span_rendering_is_the_committed_layout() {
        let mut catalog = SourceSet::new();
        let file = catalog
            .add("demo.lp".to_owned(), "p(a).\nq(X) :- r(X)\n".to_owned())
            .expect("small text admits");
        // "r(X)" occupies bytes 14..18, line 2 column 9, one-based.
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "expected `.` after the rule body".to_owned(),
            Label {
                location: Location {
                    source: file,
                    span: Span::new(ByteOffset::new(14), ByteOffset::new(18))
                        .expect("ordered endpoints"),
                },
                message: Some("the rule body ends here".to_owned()),
            },
        )
        .expect("non-empty headline");

        let rendered = human(&diagnostic, &catalog);
        let expected = "\
error[syntax::unexpected-token]: expected `.` after the rule body
 --> demo.lp:2:9
  |
2 | q(X) :- r(X)
  |         ^^^^ the rule body ends here
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn an_unresolvable_source_renders_a_named_placeholder() {
        let catalog = SourceSet::new();
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Warning,
            "w".to_owned(),
            Label {
                location: Location {
                    source: crate::source::SourceId::new(7),
                    span: Span::empty(ByteOffset::ZERO),
                },
                message: None,
            },
        )
        .expect("non-empty headline");
        let rendered = human(&diagnostic, &catalog);
        let expected = "\
warning[syntax::unexpected-token]: w
 --> <source 7: unresolved>
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn equal_secondary_renders_after_the_primary() {
        // Two labels on one span, one primary and one secondary: the
        // primary's carets come first among equals.
        let rendered = rendering_of(
            "p(a).\n",
            label_in_first_source(0, 4),
            &[label_in_first_source(0, 4)],
        );
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | p(a).
  | ^^^^
  | ----
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn missing_name_placeholder_lands_in_the_header() {
        struct NoName {
            text: String,
            index: crate::line::LineIndex,
        }
        impl crate::source::Sources for NoName {
            fn name(&self, _: SourceId) -> Option<&str> {
                None
            }
            fn text(&self, _: SourceId) -> Option<&str> {
                Some(&self.text)
            }
            fn line_index(&self, _: SourceId) -> Option<&crate::line::LineIndex> {
                Some(&self.index)
            }
        }
        let source = crate::source::Source::new(SourceId::new(0), "p(a).\n".to_owned())
            .expect("small text admits");
        let catalog = NoName {
            text: source.text().to_owned(),
            index: crate::line::LineIndex::of(&source),
        };
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "m".to_owned(),
            label_in_first_source(0, 4),
        )
        .expect("non-empty headline");
        let expected = "\
error[syntax::unexpected-token]: m
 --> <source 0: missing name>:1:1
  |
1 | p(a).
  | ^^^^
";
        assert_eq!(human(&diagnostic, &catalog), expected);
    }

    #[test]
    fn the_gutter_width_follows_the_largest_line_number() {
        // A label on the tenth line: the gutter widens to two columns.
        let rendered = rendering_of(&"a\n".repeat(10), label_in_first_source(18, 19), &[]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:10:1
   |
10 | a
   | ^
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn empty_span_at_line_start_stays_on_its_line() {
        // Byte 6 is the start of line 2; an empty span there is on
        // line 2, not pulled back onto line 1.
        let rendered = rendering_of("p(a).\nq(X).\n", label_in_first_source(6, 6), &[]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:2:1
  |
2 | q(X).
  | ^
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_label_starting_at_a_line_end_marks_that_line() {
        // The label begins at the end of line 1 (covering its
        // terminator) and ends inside line 2: the anchor line still
        // shows a minimum-width marker where the label begins.
        let rendered = rendering_of("ab\ncd", label_in_first_source(2, 4), &[]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:3
  |
1 | ab
  |   ^
2 | cd
  | ^
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_message_lands_on_an_empty_last_line() {
        // The label covers line 1 and the empty line 2's terminator, so
        // line 2 is its last touched line: the message lands there, on a
        // minimum-width row, rather than being dropped.
        let mut catalog = SourceSet::new();
        catalog
            .add("demo.lp".to_owned(), "a\n\nb".to_owned())
            .expect("small text admits");
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "m".to_owned(),
            Label {
                location: Location {
                    source: SourceId::new(0),
                    span: Span::new(ByteOffset::new(0), ByteOffset::new(3))
                        .expect("ordered endpoints"),
                },
                message: Some("here".to_owned()),
            },
        )
        .expect("non-empty headline");
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
2 | 
  | ^ here
";
        assert_eq!(human(&diagnostic, &catalog), expected);
    }

    // The editor view (base.md §7.2).

    #[test]
    fn the_payload_is_typed_self_describing_and_folded() {
        let (catalog, file, diagnostic) = editor_fixture();
        let payload = editor(&diagnostic, &catalog, ColumnEncoding::Utf16Units)
            .expect("a coherent catalog yields a payload");
        assert_eq!(payload.source, file);
        assert_eq!(payload.encoding, ColumnEncoding::Utf16Units);
        assert_eq!(payload.severity, Severity::Error);
        assert_eq!(payload.code, UNEXPECTED);
        // Bytes 15..20 on "q(é) :- r(é)": the é before the span is
        // one UTF-16 unit for two bytes, so columns are 8..12 in
        // UTF-16 units, zero-based.
        assert_eq!(
            payload.range,
            EditorRange {
                start: LineCol { line: 1, col: 8 },
                end: LineCol { line: 1, col: 12 },
            }
        );
        assert_eq!(
            payload.message,
            "expected `.` after the rule body\nnote: a note\nhelp: a help"
        );
        // The message-less secondary ships its location with the
        // headline as its message — nothing dropped silently.
        assert_eq!(payload.related.len(), 1);
        assert_eq!(
            payload.related[0].message,
            "expected `.` after the rule body"
        );
        assert_eq!(
            payload.related[0].range,
            EditorRange {
                start: LineCol { line: 1, col: 0 },
                end: LineCol { line: 1, col: 3 },
            }
        );
    }

    #[test]
    fn the_view_refuses_an_unknown_source() {
        let (_, _, diagnostic) = editor_fixture();
        let empty = SourceSet::new();
        assert_eq!(
            editor(&diagnostic, &empty, ColumnEncoding::Utf16Units),
            Err(EditorRefusal::UnknownSource {
                id: SourceId::new(0)
            })
        );
    }

    #[test]
    fn the_view_refuses_a_completeness_breach() {
        struct NameOnly;
        impl crate::source::Sources for NameOnly {
            fn name(&self, _: SourceId) -> Option<&str> {
                Some("partial.lp")
            }
            fn text(&self, _: SourceId) -> Option<&str> {
                None
            }
            fn line_index(&self, _: SourceId) -> Option<&crate::line::LineIndex> {
                None
            }
        }
        let (_, _, diagnostic) = editor_fixture();
        assert_eq!(
            editor(&diagnostic, &NameOnly, ColumnEncoding::Utf8Bytes),
            Err(EditorRefusal::IncompleteSource {
                id: SourceId::new(0),
                missing: SourceFacet::Text,
            })
        );
    }

    #[test]
    fn the_view_refuses_a_misfit_span_carrying_its_locus() {
        let (catalog, file, _) = editor_fixture();
        // Byte 9 splits the é on line 2 (line starts at 6: q=6, (=7,
        // é=8..10).
        let location = Location {
            source: file,
            span: Span::new(ByteOffset::new(9), ByteOffset::new(10)).expect("ordered endpoints"),
        };
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Warning,
            "w".to_owned(),
            Label {
                location,
                message: None,
            },
        )
        .expect("non-empty headline");
        assert_eq!(
            editor(&diagnostic, &catalog, ColumnEncoding::CodePoints),
            Err(EditorRefusal::Position {
                at: location,
                refusal: PositionRefusal::NotCharBoundary(NotCharBoundary {
                    offset: ByteOffset::new(9)
                }),
            })
        );
    }

    #[test]
    fn editor_refusals_display_the_fixable_question() {
        let refusal = EditorRefusal::IncompleteSource {
            id: SourceId::new(3),
            missing: SourceFacet::Index,
        };
        assert_eq!(
            refusal.to_string(),
            "source 3 resolved partially: missing index"
        );
        let _: &dyn std::error::Error = &refusal;
    }

    // The canonical order (base.md §7.4).

    #[test]
    fn canonical_order_groups_by_source() {
        assert_eq!(
            canonical_order(
                &diagnostic_at(0, 9, Severity::Note, UNEXPECTED),
                &diagnostic_at(1, 0, Severity::Error, UNEXPECTED),
            ),
            Ordering::Less
        );
    }

    #[test]
    fn canonical_order_then_primary_span() {
        assert_eq!(
            canonical_order(
                &diagnostic_at(0, 2, Severity::Note, UNEXPECTED),
                &diagnostic_at(0, 5, Severity::Error, UNEXPECTED),
            ),
            Ordering::Less
        );
    }

    #[test]
    fn canonical_order_puts_worst_first() {
        assert_eq!(
            canonical_order(
                &diagnostic_at(0, 2, Severity::Error, UNEXPECTED),
                &diagnostic_at(0, 2, Severity::Warning, UNEXPECTED),
            ),
            Ordering::Less
        );
    }

    #[test]
    fn canonical_order_then_identity() {
        assert_eq!(
            canonical_order(
                &diagnostic_at(0, 2, Severity::Error, OTHER),
                &diagnostic_at(0, 2, Severity::Error, UNEXPECTED),
            ),
            Ordering::Less
        );
    }

    #[test]
    fn canonical_order_equal_iff_structural() {
        assert_eq!(
            canonical_order(
                &diagnostic_at(0, 2, Severity::Error, UNEXPECTED),
                &diagnostic_at(0, 2, Severity::Error, UNEXPECTED),
            ),
            Ordering::Equal
        );
        let plain = diagnostic_at(0, 2, Severity::Error, UNEXPECTED);
        let with_note = diagnostic_at(0, 2, Severity::Error, UNEXPECTED).with_note("n".to_owned());
        assert_ne!(canonical_order(&plain, &with_note), Ordering::Equal);
        let with_fix = plain.clone().with_suggestion(one_edit(0, 0, 1, ""));
        assert_ne!(canonical_order(&plain, &with_fix), Ordering::Equal);
    }

    fn one_edit(source: u32, start: u32, end: u32, replacement: &str) -> Suggestion {
        Suggestion::new(
            "fix it".to_owned(),
            vec![Edit {
                location: Location {
                    source: SourceId::new(source),
                    span: Span::new(ByteOffset::new(start), ByteOffset::new(end))
                        .expect("ordered endpoints"),
                },
                replacement: replacement.to_owned(),
            }],
            Applicability::MachineApplicable,
        )
        .expect("one edit")
    }

    #[test]
    fn the_payload_carries_the_fix_apart_from_the_message() {
        let (catalog, _, diagnostic) = editor_fixture();
        let diagnostic = diagnostic.with_suggestion(one_edit(0, 15, 20, "s(é)"));
        let payload = editor(&diagnostic, &catalog, ColumnEncoding::Utf16Units)
            .expect("a fitting edit yields a fix");
        assert!(!payload.message.contains("fix it"));
        assert_eq!(payload.fixes.len(), 1);
        assert_eq!(payload.fixes[0].title, "fix it");
        assert_eq!(
            payload.fixes[0].applicability,
            Applicability::MachineApplicable
        );
        assert_eq!(payload.fixes[0].edits.len(), 1);
        assert_eq!(payload.fixes[0].edits[0].new_text, "s(é)");
        assert_eq!(payload.fixes[0].edits[0].source, SourceId::new(0));
    }

    #[test]
    fn the_view_refuses_an_edit_the_text_rejects() {
        let (catalog, _, diagnostic) = editor_fixture();
        let diagnostic = diagnostic.with_suggestion(one_edit(0, 0, 400, "z"));
        let refusal =
            editor(&diagnostic, &catalog, ColumnEncoding::Utf8Bytes).expect_err("past the text");
        assert!(matches!(
            refusal,
            EditorRefusal::Position {
                refusal: PositionRefusal::OutOfBounds(_),
                ..
            }
        ));
    }

    #[test]
    fn the_view_refuses_an_edit_whose_source_is_unresolved() {
        let (catalog, _, diagnostic) = editor_fixture();
        let diagnostic = diagnostic.with_suggestion(one_edit(9, 0, 0, "z"));
        let refusal =
            editor(&diagnostic, &catalog, ColumnEncoding::Utf8Bytes).expect_err("no such source");
        assert_eq!(
            refusal,
            EditorRefusal::UnknownSource {
                id: SourceId::new(9)
            }
        );
    }

    // Suggestion diffs. A one-line golden leaves the prefix, the suffix,
    // and the line-shift arithmetic unexecuted; these windows exercise
    // them (base.md §7.1).

    fn edit_at(start: u32, end: u32, replacement: &str) -> Edit {
        Edit {
            location: Location {
                source: SourceId::new(0),
                span: Span::new(ByteOffset::new(start), ByteOffset::new(end))
                    .expect("ordered endpoints"),
            },
            replacement: replacement.to_owned(),
        }
    }

    fn rendered_fix(text: &str, edits: Vec<Edit>) -> String {
        let mut catalog = SourceSet::new();
        catalog
            .add("demo.lp".to_owned(), text.to_owned())
            .expect("small text admits");
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "m".to_owned(),
            label_in_first_source(0, 1),
        )
        .expect("non-empty headline")
        .with_suggestion(
            Suggestion::new("fix it".to_owned(), edits, Applicability::MachineApplicable)
                .expect("the edits admit"),
        );
        human(&diagnostic, &catalog)
    }

    #[test]
    fn a_shared_prefix_line_stays_out_of_the_diff() {
        // "a\nb\nc" occupies bytes 0..5. The leading lines match, so only
        // the changed line is printed, numbered where it stood.
        let rendered = rendered_fix("a\nb\nc\n", vec![edit_at(0, 5, "a\nb\nC")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
3 - c
3 + C
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_deleted_trailing_line_is_the_only_row() {
        // The replacement is the common prefix and nothing after it, so
        // the new side is shorter. Only the deleted line is printed.
        let rendered = rendered_fix("a\nb\nc\n", vec![edit_at(0, 5, "a\nb")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
3 - c
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_shared_suffix_line_stays_out_of_the_diff() {
        let rendered = rendered_fix("a\nb\nc\n", vec![edit_at(0, 5, "A\nb\nc")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
1 - a
1 + A
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn an_unchanged_replacement_prints_no_changed_lines() {
        // The window equals its replacement: the common prefix consumes
        // it, and the suggestion keeps its help with no diff rows.
        let rendered = rendered_fix("a\nb\nc\n", vec![edit_at(0, 5, "a\nb\nc")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn an_inserted_middle_line_is_the_only_row() {
        // A common prefix and a common suffix leave the inserted line
        // between them. Both bounds of the suffix walk are in play:
        // the old side is the shorter one.
        let rendered = rendered_fix("a\nb\n", vec![edit_at(0, 3, "a\nX\nb")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
2 + X
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_deleted_middle_line_is_the_only_row() {
        // The new side is the shorter one, so the suffix walk stops on
        // its bound. Only the deleted line is printed.
        let rendered = rendered_fix("a\nX\nb\n", vec![edit_at(0, 5, "a\nb")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
2 - X
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn an_inserted_copy_of_a_prefix_line_is_printed() {
        // The inserted line equals the prefix line. A suffix bound that
        // reaches back into the prefix would match it and hide the
        // insertion; the bound stops at the prefix, so the copy is printed.
        let rendered = rendered_fix("a\nb\n", vec![edit_at(0, 3, "a\na\nb")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
2 + a
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_deleted_copy_of_a_prefix_line_is_printed() {
        // The deleted line equals the prefix line. A suffix bound that
        // reaches back into the prefix would match it and hide the
        // deletion; the bound stops at the prefix, so the copy is printed.
        let rendered = rendered_fix("a\na\nb\n", vec![edit_at(0, 5, "a\nb")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
2 - a
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_line_inserted_above_shifts_the_later_hunk() {
        // Replacing "a" with "a\nX" adds a line. The later hunk's new
        // line number follows that shift, and the untouched line between
        // the hunks is elided.
        let rendered = rendered_fix("a\nb\nc\n", vec![edit_at(0, 1, "a\nX"), edit_at(4, 5, "C")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
2 + X
 ..
3 - c
4 + C
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn deleting_a_newline_joins_the_following_line() {
        // The span's last byte is the newline, so the hunk takes the
        // following line with it: both old lines go, one joined line
        // replaces them.
        let rendered = rendered_fix("ab\ncd\n", vec![edit_at(2, 3, "")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | ab
  | ^
  = help: fix it
  |
1 - ab
2 - cd
1 + abcd
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_shorter_replacement_of_a_whole_line_maps_to_the_line_end() {
        // The edit ends where the line's content ends, and the
        // replacement is shorter: the new window is that replacement,
        // not the byte past it.
        let rendered = rendered_fix("ab\n", vec![edit_at(0, 2, "W")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | ab
  | ^
  = help: fix it
  |
1 - ab
1 + W
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_later_insertion_does_not_widen_an_earlier_hunk() {
        // "a\n\nb\n": the insertion of `X` before `b` is a later hunk.
        // The first hunk's window stays the first line.
        let rendered = rendered_fix("a\n\nb\n", vec![edit_at(0, 1, "A"), edit_at(3, 3, "X")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | a
  | ^
  = help: fix it
  |
1 - a
1 + A
 ..
3 - b
3 + Xb
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn a_span_starting_inside_a_character_names_that_byte() {
        // 'é' occupies bytes 1..3. Byte 2 is inside it, so the
        // placeholder names the start, not the end.
        let rendered = rendered_fix("aé", vec![edit_at(2, 3, "e")]);
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | aé
  | ^
  = help: fix it
  |
  | <edit 0 does not fit source 0: byte 2 splits a character>
";
        assert_eq!(rendered, expected);
    }

    #[test]
    fn an_index_past_its_text_names_the_disagreement() {
        // The index was built from a longer text than the catalog
        // serves. The edit fits the text; the line span does not.
        struct Disagree {
            text: String,
            index: crate::line::LineIndex,
        }
        impl crate::source::Sources for Disagree {
            fn name(&self, _: SourceId) -> Option<&str> {
                Some("demo.lp")
            }
            fn text(&self, _: SourceId) -> Option<&str> {
                Some(&self.text)
            }
            fn line_index(&self, _: SourceId) -> Option<&crate::line::LineIndex> {
                Some(&self.index)
            }
        }
        let longer = crate::source::Source::new(SourceId::new(0), "ab\n".to_owned())
            .expect("small text admits");
        let catalog = Disagree {
            text: "a".to_owned(),
            index: crate::line::LineIndex::of(&longer),
        };
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "m".to_owned(),
            label_in_first_source(0, 1),
        )
        .expect("non-empty headline")
        .with_suggestion(one_edit(0, 0, 1, "Z"));
        let expected = "\
error[syntax::unexpected-token]: m
 --> demo.lp:1:1
  |
1 | <line does not fit the resolved text>
  | ^
  = help: fix it
  |
  | <edit 0 does not fit source 0: the line index disagrees with the text>
";
        assert_eq!(human(&diagnostic, &catalog), expected);
    }

    #[test]
    fn an_index_that_admits_a_span_the_text_rejects_names_the_text() {
        // The index covers bytes the text does not. `fits` refuses the
        // edit; the position the editor reports is the text's, whose
        // end is byte 3.
        let (catalog, diagnostic) = index_longer_than_text();
        let diagnostic = diagnostic.with_suggestion(one_edit(0, 0, 4, "z"));
        assert_eq!(
            editor(&diagnostic, &catalog, ColumnEncoding::Utf8Bytes),
            Err(EditorRefusal::Position {
                at: Location {
                    source: SourceId::new(0),
                    span: Span::new(ByteOffset::new(0), ByteOffset::new(4))
                        .expect("ordered endpoints"),
                },
                refusal: PositionRefusal::OutOfBounds(crate::line::OffsetOutOfBounds {
                    offset: ByteOffset::new(4),
                    max: ByteOffset::new(3),
                }),
            })
        );
    }

    #[test]
    fn an_index_that_admits_a_mid_character_start_names_that_byte() {
        // Byte 2 sits inside 'é'. The index, built from ASCII, admits
        // it; the text does not, and the refusal names byte 2.
        let (catalog, diagnostic) = index_longer_than_text();
        let diagnostic = diagnostic.with_suggestion(one_edit(0, 2, 3, "e"));
        assert_eq!(
            editor(&diagnostic, &catalog, ColumnEncoding::Utf8Bytes),
            Err(EditorRefusal::Position {
                at: Location {
                    source: SourceId::new(0),
                    span: Span::new(ByteOffset::new(2), ByteOffset::new(3))
                        .expect("ordered endpoints"),
                },
                refusal: PositionRefusal::NotCharBoundary(NotCharBoundary {
                    offset: ByteOffset::new(2),
                }),
            })
        );
    }

    /// Text `aé` (three bytes) under an index of `abcd\n`, so the index
    /// admits offsets the text rejects.
    fn index_longer_than_text() -> (LongerIndex, Diagnostic) {
        let longer = crate::source::Source::new(SourceId::new(0), "abcd\n".to_owned())
            .expect("small text admits");
        let catalog = LongerIndex {
            text: "aé".to_owned(),
            index: crate::line::LineIndex::of(&longer),
        };
        let diagnostic = Diagnostic::new(
            UNEXPECTED,
            Severity::Error,
            "m".to_owned(),
            label_in_first_source(0, 1),
        )
        .expect("non-empty headline");
        (catalog, diagnostic)
    }

    struct LongerIndex {
        text: String,
        index: crate::line::LineIndex,
    }

    impl crate::source::Sources for LongerIndex {
        fn name(&self, _: SourceId) -> Option<&str> {
            Some("demo.lp")
        }
        fn text(&self, _: SourceId) -> Option<&str> {
            Some(&self.text)
        }
        fn line_index(&self, _: SourceId) -> Option<&crate::line::LineIndex> {
            Some(&self.index)
        }
    }
}

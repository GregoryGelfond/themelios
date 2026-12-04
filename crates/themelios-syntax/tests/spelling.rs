//! The non-canonical spelling hint (docs/design/syntax.md §7.2): `==`
//! in an error-free statement, repaired to `=` by one machine-applicable
//! edit. What it proves: the repair preserves spelling-equivalence and
//! does not add errors; the two dialects agree on it; theory mode does
//! not see it; and the lexer keeps `=` a token wherever `==` was one.

use std::fs;
use std::path::PathBuf;

use themelios_base::diagnostic::{Applicability, ToDiagnostic};
use themelios_base::line::ColumnEncoding;
use themelios_base::source::{Source, SourceId, SourceSet};
use themelios_base::span::{ByteOffset, Span};
use themelios_base::view::{editor, human};
use themelios_syntax::ast::Program;
use themelios_syntax::diagnostic::{Synonym, SyntaxErrorKind};
use themelios_syntax::dialect::Dialect;
use themelios_syntax::equiv::{Certificate, equivalent};
use themelios_syntax::lexer::Lexer;
use themelios_syntax::parse::{Parse, parse};
use themelios_syntax::token::{LexMode, TokenSource};
use themelios_syntax::tree::SyntaxKind;

fn parsed(text: &str, dialect: Dialect) -> Parse<Program> {
    let source = Source::new(SourceId::new(0), text.to_owned()).expect("admits");
    parse(&source, dialect)
}

fn hint_edits(text: &str) -> Vec<(Span, String)> {
    let parse = parsed(text, Dialect::Clingo);
    let mut edits = Vec::new();
    for diagnostic in parse.diagnostics() {
        if !matches!(
            diagnostic.kind(),
            SyntaxErrorKind::NonCanonicalSpelling { .. }
        ) {
            continue;
        }
        for suggestion in diagnostic.to_diagnostic().suggestions() {
            assert_eq!(suggestion.applicability(), Applicability::MachineApplicable);
            for edit in suggestion.edits() {
                edits.push((edit.location.span, edit.replacement.clone()));
            }
        }
    }
    edits
}

/// Apply the edits from the back, so each earlier span keeps its offset.
fn repaired(text: &str, edits: &[(Span, String)]) -> String {
    let mut ordered = edits.to_vec();
    ordered.sort_by_key(|(span, _)| std::cmp::Reverse(span.start().get()));
    let mut out = text.to_owned();
    for (span, replacement) in ordered {
        let start = usize::try_from(span.start().get()).expect("offset fits");
        let end = usize::try_from(span.end().get()).expect("offset fits");
        out.replace_range(start..end, &replacement);
    }
    out
}

fn has_spelling_hint(text: &str, dialect: Dialect) -> bool {
    parsed(text, dialect)
        .diagnostics()
        .iter()
        .any(|diagnostic| {
            matches!(
                diagnostic.kind(),
                SyntaxErrorKind::NonCanonicalSpelling {
                    spelling: Synonym::DoubleEquals,
                }
            )
        })
}

#[test]
fn repairing_double_equals_keeps_spelling_equivalence() {
    let mut checked = 0usize;
    for path in corpus_files() {
        let text = fs::read_to_string(&path).expect("corpus file reads");
        let original = parsed(&text, Dialect::Clingo);
        if original.has_errors() {
            continue;
        }
        let edits = hint_edits(&text);
        if edits.is_empty() {
            continue;
        }
        let fixed_text = repaired(&text, &edits);
        let fixed = parsed(&fixed_text, Dialect::Clingo);
        assert!(
            equivalent(&original, &fixed, Certificate::UpToSpelling).is_ok(),
            "{}: the repair is not spelling-equivalent",
            path.display()
        );
        assert!(
            !has_spelling_hint(&fixed_text, Dialect::Clingo),
            "{}: the repaired text still spells `==`",
            path.display()
        );
        assert!(
            fixed.errors().count() <= original.errors().count(),
            "{}: the repair added an error",
            path.display()
        );
        assert_eq!(original.has_errors(), fixed.has_errors());
        checked += 1;
    }
    assert!(checked > 0, "the corpus contains an error-free `==`");
}

#[test]
fn a_program_and_its_canonical_spelling_share_errors_and_shape() {
    for (left, right) in [
        ("p(X) :- q(X), X == 1.\n", "p(X) :- q(X), X = 1.\n"),
        ("#const n == 3.\n", "#const n = 3.\n"),
        ("p(1 2) :- X == 1.\n", "p(1 2) :- X = 1.\n"),
    ] {
        let original = parsed(left, Dialect::Clingo);
        let fixed = parsed(right, Dialect::Clingo);
        assert_eq!(original.has_errors(), fixed.has_errors(), "{left}");
        assert!(
            equivalent(&original, &fixed, Certificate::UpToSpelling).is_ok(),
            "{left}"
        );
    }
}

#[test]
fn the_dialects_agree_on_double_equals() {
    for text in [
        "p(X) :- q(X), X == 1.\n",
        "#const n == 3.\n",
        "q :- #count { X : p(X) } == 3.\n",
        "p :- X==1, q(X).\n",
        "&sum { x } == 1.\n",
    ] {
        let clingo = parsed(text, Dialect::Clingo);
        let core = parsed(text, Dialect::AspCore2);
        assert_eq!(
            clingo
                .diagnostics()
                .iter()
                .map(|d| d.kind().clone())
                .collect::<Vec<_>>(),
            core.diagnostics()
                .iter()
                .map(|d| d.kind().clone())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn theory_mode_does_not_hint_double_equals() {
    assert!(!has_spelling_hint("&sum { x } == 1.\n", Dialect::Clingo));
}

#[test]
fn an_error_in_the_statement_suppresses_the_hint() {
    assert!(!has_spelling_hint("p(1 2) :- X == 1.\n", Dialect::Clingo));
}

#[test]
fn a_lexical_error_in_the_statement_suppresses_the_hint() {
    // `$$$` is placed inside an `ERROR` node, so the statement is not
    // error-free and the hint stays quiet.
    assert!(!has_spelling_hint("p(X) :- X == $$$.\n", Dialect::Clingo));
}

#[test]
fn an_error_in_another_statement_leaves_the_hint() {
    // The spans do not meet: half-open, and the error starts after
    // the statement that holds `==`.
    assert!(has_spelling_hint("p(X) :- X == 1.\n$$$\n", Dialect::Clingo));
}

#[test]
fn an_intruder_sharing_the_statement_suppresses_the_hint() {
    // `q` is not wrapped in an `ERROR` node, and its diagnostic sits
    // inside the statement that holds `==`, so the spans meet and the
    // hint stays quiet.
    assert!(!has_spelling_hint("p(X) :- X == 1 q.\n", Dialect::Clingo));
}

#[test]
fn a_missing_dot_after_the_statement_leaves_the_hint() {
    // The missing-dot diagnostic is an empty span at the statement's
    // end. Half-open, that span does not meet the statement.
    assert!(has_spelling_hint("p(X) :- X == 1", Dialect::Clingo));
}

#[test]
fn an_error_ending_where_the_statement_starts_leaves_the_hint() {
    // The earlier statement's diagnostic ends at the byte where this
    // statement starts. Half-open, the spans touch and do not meet.
    assert!(has_spelling_hint("q(.p(X) :- X == 1.\n", Dialect::Clingo));
}

#[test]
fn a_warning_in_the_statement_leaves_the_hint() {
    // A doc comment inside the head is a warning. Only an error
    // suppresses the hint.
    assert!(has_spelling_hint(
        "p(%! note\nX) :- X == 1.\n",
        Dialect::Clingo
    ));
}

#[test]
fn the_hint_renders_for_a_person_and_an_editor() {
    let text = "p(X) :- X == 1.\n";
    let mut catalog = SourceSet::new();
    let file = catalog
        .add("input.lp".to_owned(), text.to_owned())
        .expect("admits");
    let source = Source::new(file, text.to_owned()).expect("admits");
    let parse = parse(&source, Dialect::Clingo);
    let diagnostic = parse
        .diagnostics()
        .iter()
        .next()
        .expect("the hint")
        .to_diagnostic();
    let rendered = human(&diagnostic, &catalog);
    assert!(rendered.contains("hint[syntax::non-canonical-spelling]"));
    assert!(rendered.contains("write `=`"));
    let payload =
        editor(&diagnostic, &catalog, ColumnEncoding::Utf8Bytes).expect("the editor view");
    assert_eq!(payload.fixes.len(), 1);
    assert_eq!(
        payload.fixes[0].applicability,
        Applicability::MachineApplicable
    );
    assert_eq!(payload.fixes[0].title, "write `=`");
    assert!(!payload.message.contains("write `=`"));
}

/// Token texts that are one token on their own. The law is an
/// implication over pairs, so a text that fuses with a neighbor is
/// simply a pair the premise rejects.
const ROSTER: &[&str] = &[
    "p", "X", "_", "1", "0", "(", ")", "{", "}", "[", "]", ",", ".", ":", ";", "|", "+", "-", "*",
    "/", "\\", "..", ":-", "not", "#inf", "#count", "&", "~", "?", "!", "<", ">", "<=", ">=", "!=",
    "<>", "=", "==", "@",
];

fn lexemes(text: &str) -> Vec<(SyntaxKind, String)> {
    let source = Source::new(SourceId::new(0), text.to_owned()).expect("admits");
    let lexer = Lexer::new(&source, Dialect::Clingo);
    let mut at = ByteOffset::ZERO;
    let mut out = Vec::new();
    loop {
        let token = lexer
            .token_at(at, LexMode::Normal)
            .expect("a char boundary");
        if token.kind == SyntaxKind::EOF {
            break;
        }
        let len = u32::try_from(token.text.len()).expect("a token fits");
        out.push((token.kind, token.text.to_owned()));
        at = at.checked_add(len).expect("the offset fits");
    }
    out
}

#[test]
fn an_equals_stays_a_token_wherever_double_equals_was() {
    for left in ROSTER {
        for right in ROSTER {
            if right.starts_with('=') {
                continue;
            }
            let doubled = format!("{left}=={right}");
            let tokens = lexemes(&doubled);
            if tokens.len() != 3
                || tokens[0].1 != *left
                || tokens[1].1 != "=="
                || tokens[2].1 != *right
            {
                continue;
            }
            let single = format!("{left}={right}");
            let canon = lexemes(&single);
            assert_eq!(
                canon.len(),
                3,
                "{single}: `=` did not stay one token where `==` was"
            );
            assert_eq!(canon[0].1, *left, "{single}");
            assert_eq!(canon[1], (SyntaxKind::EQ, "=".to_owned()), "{single}");
            assert_eq!(canon[2].1, *right, "{single}");
        }
    }
}

fn corpus_files() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    let mut found = Vec::new();
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).expect("corpus directory reads") {
            let path = entry.expect("corpus entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "lp") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

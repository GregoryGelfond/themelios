//! The common working vocabulary for parsing and reading source under the
//! one grammar: the parse doors — the file door and the string door — and
//! their result, the declared dialect, the tree — its cursors, its kind
//! roster, the role of a token, the traits of its typed views, `AstNode`
//! and `AstToken` — comment attachment, the fusion oracle, the two
//! certificates, and the typed diagnostics; plus the typed AST and the
//! base tier, each as a module. Glob-import it —
//! `use themelios_syntax::prelude::*;`.
//!
//! It is a superset of the crate-root re-exports. The typed AST is reached
//! through `ast`, never as a flat glob of its type names — `ast::Program`,
//! `ast::Statement`, `ast::Rule`, `ast::Atom` — because those names are the
//! program tier's names too (`themelios_program::Program`, …), and a client
//! that globs both tiers' preludes must meet no ambiguity; the `AstToken`
//! trait is flat beside `AstNode`, so the token behind a yielded `Comment`
//! — `syntax`, `text` — needs no second import. The base tier is
//! reached the same way — `base::source::Source`. Advanced surfaces are
//! reached by their module path, not here: the general parse doors,
//! `NestingLimit`, `EntryPoint`, `with_required_stack`, and the identity the
//! string door mints, `STRING_INPUT_SOURCE_ID` (`parse`); the token sources
//! and the lexer (`token`, `lexer`); the by-node bulk readers and the
//! source-slice door — `tree::roles_of` beside the flat `role`,
//! `tree::source_text`, the bracket-pair table `tree::closer_of`, the
//! significant-child and trivia walk in `attach` (`significant_children`,
//! `is_skipped`), and the per-token content projections
//! `equiv::content`/`equiv::compared` — each read through its module beside
//! the flat door it serves; and, in `tree`, rowan's `Direction` — the
//! program tier has a `Direction` of its own — and the coordinate seam,
//! whose `size_of` would shadow the standard prelude's. So this prelude
//! stays safe to glob.
//!
//! ```
//! use themelios_syntax::prelude::*;
//!
//! let text = "p(1). q(X) :- p(X).\n".to_owned();
//! let source = base::source::Source::new(base::source::SourceId::new(0), text)?;
//! let parsed: Parse<ast::Program> = parse(&source, Dialect::Clingo);
//! assert!(!parsed.has_errors());
//! assert_eq!(parsed.syntax().kind(), SyntaxKind::PROGRAM);
//! assert_eq!(parsed.tree().statements().count(), 2);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! After the glob, `Program` names nothing; `ast::Program` names the root:
//!
//! ```compile_fail
//! use themelios_syntax::prelude::*;
//!
//! fn takes(_program: Program) {}
//! ```

pub use crate::ast::{self, AstToken};
pub use crate::attach::{
    Attachment, NotAttachable, Slot, attachment, attachments, comments, empty_line_between,
    line_breaks_between, same_line,
};
pub use crate::base;
pub use crate::diagnostic::{
    Expected, ExpectedSet, GrammarWord, KnownMistake, MisplacedDoc, Related, RelatedLocus,
    RestrictedForm, Restriction, SourceBreach, StringDefect, Synonym, SyntaxClass, SyntaxError,
    SyntaxErrorKind,
};
pub use crate::dialect::Dialect;
pub use crate::equiv::{
    Certificate, Mismatch, Side, canonical_spelling, comment_sequence, equivalent,
    non_whitespace_tokens, token_stream,
};
pub use crate::fusion::{
    LexContext, Separator, lex_mode_of, separator, separator_between, theory_operator,
};
pub use crate::parse::{Parse, parse, parse_str};
pub use crate::token::LexMode;
pub use crate::tree::{
    Asp, AstChildren, AstNode, AstPtr, GreenNode, NodeOrToken, Preorder, PreorderWithTokens,
    SyntaxElement, SyntaxElementChildren, SyntaxKind, SyntaxNode, SyntaxNodeChildren,
    SyntaxNodePtr, SyntaxText, SyntaxToken, TextRange, TextSize, TokenAtOffset, TokenRole,
    WalkEvent, role,
};

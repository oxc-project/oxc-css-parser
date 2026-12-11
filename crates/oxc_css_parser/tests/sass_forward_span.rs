use oxc_css_parser::{Allocator, ParserBuilder, Syntax, ast::*};

/// The text of the first statement's `@forward` prelude and of its `show` / `hide` clause.
fn spans(source: &str) -> (&str, Option<&str>) {
    let allocator = Allocator::default();
    let mut parser = ParserBuilder::new(&allocator, source).syntax(Syntax::Scss).build();
    let stylesheet = parser.parse::<Stylesheet>().unwrap();
    let Some(Statement::AtRule(at_rule)) = stylesheet.statements.first() else {
        panic!("expected an at-rule");
    };
    let Some(AtRulePrelude::SassForward(forward)) = &at_rule.prelude else {
        panic!("expected a `@forward` prelude");
    };
    assert_eq!(at_rule.span.end, forward.span.end, "{source}");
    (forward.span.slice(source), forward.visibility.as_ref().map(|v| v.span.slice(source)))
}

// The prelude runs to its last clause, and a visibility clause ends at its last member, before the `;`
#[test]
fn forward_prelude_spans_its_clauses() {
    assert_eq!(spans("@forward \"b\";"), ("\"b\"", None));
    assert_eq!(spans("@forward \"b\" as p-*;"), ("\"b\" as p-*", None));
    assert_eq!(spans("@forward \"b\" show a, $b ;"), ("\"b\" show a, $b", Some("show a, $b")));
    assert_eq!(
        spans("@forward \"b\" hide a // c\n  , b;"),
        ("\"b\" hide a // c\n  , b", Some("hide a // c\n  , b"))
    );
    assert_eq!(
        spans("@forward \"b\" as p-* show a with ($x: 1);"),
        ("\"b\" as p-* show a with ($x: 1)", Some("show a"))
    );
}

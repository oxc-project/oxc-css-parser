use oxc_css_parser::{Allocator, ParserBuilder, Syntax, ast::*};

/// Parses `source` (one rule with one declaration) and passes the declaration's first value to `check`.
fn with_first_value(source: &str, syntax: Syntax, check: impl FnOnce(&ComponentValue<'_>)) {
    let allocator = Allocator::default();
    let mut parser = ParserBuilder::new(&allocator, source).syntax(syntax).build();
    let stylesheet = parser.parse::<Stylesheet>().unwrap();
    assert!(parser.recoverable_errors().is_empty(), "{:?}", parser.recoverable_errors());
    let Some(Statement::QualifiedRule(rule)) = stylesheet.statements.first() else {
        panic!("expected a rule");
    };
    let Some(Statement::Declaration(decl)) = rule.block.statements.first() else {
        panic!("expected a declaration");
    };
    check(&decl.value[0]);
}

// An unquoted body may be padded before its `)`: the span still ends at the `)`
#[test]
fn unquoted_url_spans_to_its_paren() {
    for (source, syntax) in [
        ("a { b: url(a.png) }", Syntax::Css),
        ("a { b: url( a.png ) }", Syntax::Css),
        ("a { b: url(\n  a.png\n) }", Syntax::Css),
        ("a { b: url( a#{$x}.png ) }", Syntax::Scss),
        ("a { b: url(a#{$x}) }", Syntax::Scss),
    ] {
        with_first_value(source, syntax, |value| {
            let ComponentValue::Url(url) = value else { panic!("expected a url: {source}") };
            assert!(
                url.span.slice(source).ends_with(')'),
                "{source}: {:?}",
                url.span.slice(source)
            );
            assert!(url.span.slice(source).starts_with("url("), "{source}");
        });
    }
}

use oxc_css_parser::{Allocator, ParserBuilder, Syntax, ast::*};

#[test]
fn raw_prelude_keeps_semicolons_inside_balanced_groups() {
    let allocator = Allocator::default();
    let source = "10(foo;bar) {}\nx: fn(a;b) {}";
    let mut parser = ParserBuilder::new(&allocator, source).syntax(Syntax::Css).build();
    let stylesheet = parser.parse::<Stylesheet>().unwrap();
    assert!(parser.recoverable_errors().is_empty(), "{:?}", parser.recoverable_errors());
    assert_eq!(stylesheet.statements.len(), 2);

    let expected = ["10(foo;bar)", "x: fn(a;b)"];
    for (statement, expected) in stylesheet.statements.iter().zip(expected) {
        let Statement::UnknownQualifiedRule(rule) = statement else {
            panic!("expected raw-prelude rule, got {statement:?}");
        };
        assert_eq!(rule.prelude.span.slice(source), expected);
    }
}

/// The kind of each statement in the first rule's block.
fn block_kinds(source: &str, syntax: Syntax) -> Vec<&'static str> {
    let allocator = Allocator::default();
    let mut parser = ParserBuilder::new(&allocator, source).syntax(syntax).build();
    let stylesheet = parser.parse::<Stylesheet>().unwrap();
    assert!(parser.recoverable_errors().is_empty(), "{:?}", parser.recoverable_errors());
    let Statement::QualifiedRule(rule) = &stylesheet.statements[0] else {
        panic!("expected qualified rule");
    };
    rule.block
        .statements
        .iter()
        .map(|statement| match statement {
            Statement::UnknownQualifiedRule(..) => "raw-prelude",
            Statement::QualifiedRule(..) => "rule",
            Statement::Declaration(..) => "declaration",
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}

// Inside a block, whitespace after the colon rules out a selector (`x: y {}` is a raw-prelude rule),
// while a glued `x:y {}` or `x::y {}` is still one.
#[test]
fn colon_whitespace_decides_selector_or_raw_prelude() {
    let source = "a {\n  x: y {}\n  x:\ty {}\n  x:y {}\n  x::y {}\n  x: y;\n}";
    assert_eq!(
        block_kinds(source, Syntax::Css),
        ["raw-prelude", "raw-prelude", "rule", "rule", "declaration"]
    );
}

// Scss: `x: y {}` is a nested property, and a glued `x:y {}` is still a selector.
#[test]
fn scss_colon_whitespace_decides_selector_or_nested_property() {
    let source = "a {\n  x: y {\n    z: w;\n  }\n  x:y {}\n  x: y;\n}";
    assert_eq!(block_kinds(source, Syntax::Scss), ["declaration", "rule", "declaration"]);
}

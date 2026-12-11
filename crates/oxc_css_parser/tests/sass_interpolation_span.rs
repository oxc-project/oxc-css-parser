use oxc_css_parser::{Allocator, ParserBuilder, Syntax, ast::*};

/// Parses `source` as SCSS (one rule with one declaration) and passes the declaration's first value to `check`.
fn with_first_value(source: &str, check: impl FnOnce(&ComponentValue<'_>)) {
    let allocator = Allocator::default();
    let mut parser = ParserBuilder::new(&allocator, source).syntax(Syntax::Scss).build();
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

/// Each `#{...}` spans its braces, the comments inside them included, and its expression sits inside.
fn assert_spans(source: &str, interpolations: &[&SassInterpolation<'_>], expected: &[&str]) {
    let slices: Vec<_> = interpolations.iter().map(|i| i.span.slice(source)).collect();
    assert_eq!(slices, expected, "{source}");
    for interpolation in interpolations {
        assert!(interpolation.span.start < interpolation.expr.span().start, "{source}");
        assert!(interpolation.expr.span().end < interpolation.span.end, "{source}");
    }
}

#[test]
fn ident_interpolation_spans_its_braces() {
    let source = "a { b: x#{ $a /* c */ }#{/* d */$b}y }";
    with_first_value(source, |value| {
        let ComponentValue::InterpolableIdent(InterpolableIdent::SassInterpolated(ident)) = value
        else {
            panic!("expected an interpolated ident");
        };
        let interpolations: Vec<_> = ident
            .elements
            .iter()
            .filter_map(|e| match e {
                SassInterpolatedIdentElement::Expression(i) => Some(i),
                _ => None,
            })
            .collect();
        assert_spans(source, &interpolations, &["#{ $a /* c */ }", "#{/* d */$b}"]);
    });
}

#[test]
fn string_interpolation_spans_its_braces() {
    let source = r#"a { b: "x#{ $a /* c */ }#{$b}y" }"#;
    with_first_value(source, |value| {
        let ComponentValue::InterpolableStr(InterpolableStr::SassInterpolated(str)) = value else {
            panic!("expected an interpolated string");
        };
        let interpolations: Vec<_> = str
            .elements
            .iter()
            .filter_map(|e| match e {
                SassInterpolatedStrElement::Expression(i) => Some(i),
                SassInterpolatedStrElement::Static(_) => None,
            })
            .collect();
        assert_spans(source, &interpolations, &["#{ $a /* c */ }", "#{$b}"]);
    });
}

#[test]
fn url_interpolation_spans_its_braces() {
    let source = "a { b: url(x#{ $a /* c */ }y) }";
    with_first_value(source, |value| {
        let ComponentValue::Url(url) = value else { panic!("expected a url") };
        let Some(UrlValue::SassInterpolated(url)) = &url.value else {
            panic!("expected an interpolated url");
        };
        let interpolations: Vec<_> = url
            .elements
            .iter()
            .filter_map(|e| match e {
                SassInterpolatedUrlElement::Expression(i) => Some(i),
                SassInterpolatedUrlElement::Static(_) => None,
            })
            .collect();
        assert_spans(source, &interpolations, &["#{ $a /* c */ }"]);
    });
}

// An id selector whose name continues into `#{...}` reads the static head, the interpolation and the tail,
// with the name's span starting at the `#{` as it did when the head was inserted into a parsed interpolation.
#[test]
fn id_selector_interpolation_keeps_its_static_head() {
    let source = "#id#{$x}y { }";
    let allocator = Allocator::default();
    let mut parser = ParserBuilder::new(&allocator, source).syntax(Syntax::Scss).build();
    let stylesheet = parser.parse::<Stylesheet>().unwrap();
    let Some(Statement::QualifiedRule(rule)) = stylesheet.statements.first() else {
        panic!("expected a rule");
    };
    let [ComplexSelectorChild::CompoundSelector(compound)] = rule.selector.selectors[0].children
    else {
        panic!("expected one compound selector");
    };
    let [SimpleSelector::Id(IdSelector { name: InterpolableIdent::SassInterpolated(name), .. })] =
        compound.children
    else {
        panic!("expected one interpolated id selector");
    };
    let elements: Vec<_> = name
        .elements
        .iter()
        .map(|e| match e {
            SassInterpolatedIdentElement::Static(part) => ("static", part.span.slice(source)),
            SassInterpolatedIdentElement::Expression(i) => ("expression", i.span.slice(source)),
            SassInterpolatedIdentElement::Placeholder(_) => ("placeholder", ""),
        })
        .collect();
    assert_eq!(elements, [("static", "id"), ("expression", "#{$x}"), ("static", "y")]);
    assert_eq!(name.span.slice(source), "#{$x}y");
}

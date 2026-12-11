//! The AST shapes behind less.js-specific syntax: calc parens, `./`, slashed combinators,
//! the variable-declaration boundary.

use oxc_css_parser::{Allocator, ParserBuilder, Syntax, ast::*};

fn parse_less(code: &'static str) -> Stylesheet<'static> {
    let allocator = Box::leak(Box::new(Allocator::default()));
    let mut parser = ParserBuilder::new(allocator, code).syntax(Syntax::Less).build();
    let ss = parser.parse::<Stylesheet>().unwrap();
    assert!(
        parser.recoverable_errors().is_empty(),
        "recoverable errors: {:?}",
        parser.recoverable_errors()
    );
    ss
}

fn first_rule<'a>(ss: &'a Stylesheet<'static>) -> &'a QualifiedRule<'static> {
    let Statement::QualifiedRule(rule) = &ss.statements[0] else {
        panic!("expected qualified rule");
    };
    rule
}

fn first_declaration_value<'a>(ss: &'a Stylesheet<'static>) -> &'a [ComponentValue<'static>] {
    let Statement::Declaration(decl) = &first_rule(ss).block.statements[0] else {
        panic!("expected declaration");
    };
    decl.value
}

fn text(code: &str, span: oxc_css_parser::pos::Span) -> &str {
    span.slice(code)
}

// A parenthesized calc operand keeps its parens, redundant pairs included.
#[test]
fn calc_parens_are_kept() {
    let code = "a { h: calc(50% + ((@var - 20px))); }";
    let ss = parse_less(code);
    let [ComponentValue::Function(func)] = first_declaration_value(&ss) else {
        panic!("expected function");
    };
    let [ComponentValue::Calc(calc)] = func.args else {
        panic!("expected calc, got {:?}", func.args);
    };
    let ComponentValue::CalcParenthesized(outer) = &*calc.right else {
        panic!("expected parenthesized operand, got {:?}", calc.right);
    };
    assert_eq!(text(code, outer.span), "((@var - 20px))");
    let ComponentValue::CalcParenthesized(inner) = &*outer.expr else {
        panic!("expected the inner parens, got {:?}", outer.expr);
    };
    assert_eq!(text(code, inner.span), "(@var - 20px)");
    assert!(matches!(&*inner.expr, ComponentValue::Calc(..)));
}

// `./` is its own operator: `math=parens-division` divides on it where a plain `/` would not.
#[test]
fn dot_division_is_its_own_operator() {
    let code = "a { c: 2px ./ 2; }";
    let ss = parse_less(code);
    let [ComponentValue::LessBinaryOperation(op)] = first_declaration_value(&ss) else {
        panic!("expected a binary operation, got {:?}", first_declaration_value(&ss));
    };
    assert!(matches!(op.op.kind, LessOperationOperatorKind::DotDivision));
    assert_eq!(text(code, op.op.span), "./");
}

// An escaped string can have whitespace, including a newline, and comments after the `~`.
#[test]
fn escaped_string_allows_whitespace_after_tilde() {
    let escaped = |code: &'static str| {
        let ss = parse_less(code);
        let [ComponentValue::LessEscapedStr(escaped)] = first_declaration_value(&ss) else {
            panic!("expected an escaped string, got {:?}", first_declaration_value(&ss));
        };
        text(code, escaped.span)
    };
    assert_eq!(escaped("a { w: ~ \"x\"; }"), "~ \"x\"");
    assert_eq!(escaped("a { w: ~ /* c */ \"x\"; }"), "~ /* c */ \"x\"");

    // A variable value is parsed on its own path.
    let code = "a { @v: ~\n  'y'; }";
    let ss = parse_less(code);
    let Statement::LessVariableDeclaration(decl) = &first_rule(&ss).block.statements[0] else {
        panic!("expected a variable declaration");
    };
    let ComponentValue::LessEscapedStr(escaped) = &decl.value else {
        panic!("expected an escaped string, got {:?}", decl.value);
    };
    assert_eq!(text(code, escaped.span), "~\n  'y'");
}

// `/deep/` keeps its own kind; any other less.js `/name/` is `Slashed`, its name in the span.
#[test]
fn slashed_combinators_keep_their_name() {
    let combinator = |code: &'static str| {
        let ss = parse_less(code);
        let children = &first_rule(&ss).selector.selectors[0].children;
        let ComplexSelectorChild::Combinator(combinator) = &children[1] else {
            panic!("expected combinator, got {children:?}");
        };
        (format!("{:?}", combinator.kind), text(code, combinator.span))
    };
    assert_eq!(combinator(".a /deep/ .b {}"), ("Deep".to_owned(), "/deep/"));
    assert_eq!(combinator(".a /shadow/ .b {}"), ("Slashed".to_owned(), "/shadow/"));
}

// A variable whose typed value stops before the statement end is not a declaration:
// `@page :first { ... }` is an at-rule even when a `;` follows later.
#[test]
fn page_at_rule_is_not_a_variable_declaration() {
    let code = "@page :first { margin: 3cm; }\n@x: 1;";
    let ss = parse_less(code);
    assert!(
        matches!(&ss.statements[0], Statement::AtRule(at_rule) if at_rule.name.span.slice(code) == "page")
    );
    assert!(matches!(&ss.statements[1], Statement::LessVariableDeclaration(..)));
}

// The permissive read stays for values the typed grammar cannot start on.
#[test]
fn permissive_variable_value_still_parses() {
    let ss = parse_less("@this: () => { anything; until the semi; };");
    assert!(matches!(&ss.statements[0], Statement::LessVariableDeclaration(..)));
}

// less.js accepts a percentage as a selector element, so it is a rule outside `@keyframes`:
// in a detached ruleset and next to other selectors.
#[test]
fn percentage_is_a_selector_outside_keyframes() {
    let code = "@keyframes: { 0%, 50.5% { top: 0; } };
@v: fn({ from, 50% { top: 0; } });
.a 50% {}
@keyframes k { from, 50% {} 50% {} FROM {} foo {} from when (@x) {} }";
    let ss = parse_less(code);
    let rule_selector = |value: &ComponentValue<'static>| {
        let ComponentValue::LessDetachedRuleset(ruleset) = value else {
            panic!("expected a detached ruleset, got {value:?}");
        };
        let [Statement::QualifiedRule(rule)] = ruleset.block.statements else {
            panic!("expected one rule, got {:?}", ruleset.block.statements);
        };
        text(code, rule.selector.span)
    };
    // `@keyframes:` is a variable, not the at-rule.
    let Statement::LessVariableDeclaration(decl) = &ss.statements[0] else {
        panic!("expected a variable declaration, got {:?}", ss.statements[0]);
    };
    assert_eq!(rule_selector(&decl.value), "0%, 50.5%");
    let Statement::LessVariableDeclaration(decl) = &ss.statements[1] else {
        panic!("expected a variable declaration, got {:?}", ss.statements[1]);
    };
    let ComponentValue::Function(func) = &decl.value else {
        panic!("expected a function, got {:?}", decl.value);
    };
    let [arg] = func.args else {
        panic!("expected one argument, got {:?}", func.args);
    };
    assert_eq!(rule_selector(arg), "from, 50%");

    // `.a 50%`: a descendant combinator, then the percentage compound
    let Statement::QualifiedRule(rule) = &ss.statements[2] else {
        panic!("expected a rule, got {:?}", ss.statements[2]);
    };
    let [_, ComplexSelectorChild::Combinator(..), ComplexSelectorChild::CompoundSelector(compound)] =
        rule.selector.selectors[0].children
    else {
        panic!("expected `.a 50%`, got {:?}", rule.selector.selectors[0].children);
    };
    let [SimpleSelector::LessPercentage(percentage)] = compound.children else {
        panic!("expected a percentage selector, got {:?}", compound.children);
    };
    assert_eq!(text(code, percentage.span), "50%");

    // Inside `@keyframes` it stays a keyframe block, ident-led or not;
    // only `from` / `to` (any case) leads one there, any other ident-led rule stays a rule.
    let Statement::AtRule(at_rule) = &ss.statements[3] else {
        panic!("expected an at-rule, got {:?}", ss.statements[3]);
    };
    let Some(block) = &at_rule.block else {
        panic!("expected a block");
    };
    assert!(
        matches!(
            block.statements,
            [
                Statement::KeyframeBlock(..),
                Statement::KeyframeBlock(..),
                Statement::KeyframeBlock(..),
                Statement::QualifiedRule(..),
                Statement::LessConditionalQualifiedRule(..),
            ]
        ),
        "expected keyframe blocks, got {:?}",
        block.statements
    );
}

// A mixin path without parens or lookups is no call in a value (less.js `mixin.call(inValue)`):
// a variable keeps it as text, so the gap in `.a .b` is still a descendant combinator for `@{v}`.
#[test]
fn bare_mixin_path_in_variable_value_is_raw() {
    let code = "@v: .a .b;\n@p: .a:hover > .b;\n@c: .ns .m();\n@l: .ns.m[@r];";
    let ss = parse_less(code);
    let decl = |i: usize| {
        let Statement::LessVariableDeclaration(decl) = &ss.statements[i] else {
            panic!("expected a variable declaration, got {:?}", ss.statements[i]);
        };
        decl
    };
    assert!(decl(0).value_is_raw);
    assert_eq!(text(code, decl(0).value.span()), ".a .b");
    assert!(decl(1).value_is_raw);
    assert_eq!(text(code, decl(1).value.span()), ".a:hover > .b");

    // With parens or a lookup it is a call
    assert!(!decl(2).value_is_raw);
    assert!(matches!(decl(2).value, ComponentValue::LessMixinCall(..)));
    assert!(!decl(3).value_is_raw);
    assert!(matches!(decl(3).value, ComponentValue::LessNamespaceValue(..)));
}

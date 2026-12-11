//! All kinds of AST nodes are here.

use crate::{pos::Span, tokenizer::TokenWithSpan};
use oxc_allocator::Box;
#[cfg(feature = "serialize")]
use serde::Serialize;

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct AnPlusB {
    pub span: Span,
    pub a: i32,
    pub b: i32,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct AtRule<'a> {
    pub span: Span,
    pub name: Ident<'a>,
    pub prelude: Option<AtRulePrelude<'a>>,
    pub block: Option<SimpleBlock<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum AtRulePrelude<'a> {
    Charset(Str<'a>),
    ColorProfile(ColorProfilePrelude<'a>),
    Container(ContainerPrelude<'a>),
    CounterStyle(InterpolableIdent<'a>),
    CustomMedia(Box<'a, CustomMedia<'a>>),
    CustomSelector(Box<'a, CustomSelectorPrelude<'a>>),
    Document(DocumentPrelude<'a>),
    FontFeatureValues(FontFamilyName<'a>),
    FontPaletteValues(InterpolableIdent<'a>),
    Import(Box<'a, ImportPrelude<'a>>),
    Keyframes(KeyframesName<'a>),
    Layer(LayerNames<'a>),
    LessImport(Box<'a, LessImportPrelude<'a>>),
    LessPlugin(Box<'a, LessPlugin<'a>>),
    Media(MediaQueryList<'a>),
    Namespace(Box<'a, NamespacePrelude<'a>>),
    Nest(SelectorList<'a>),
    Page(PageSelectorList<'a>),
    PositionTry(InterpolableIdent<'a>),
    Property(InterpolableIdent<'a>),
    SassAtRoot(SassAtRoot<'a>),
    SassContent(SassContent<'a>),
    SassEach(Box<'a, SassEach<'a>>),
    SassExpr(Box<'a, ComponentValue<'a>>),
    SassExtend(Box<'a, SassExtend<'a>>),
    SassFor(Box<'a, SassFor<'a>>),
    SassForward(Box<'a, SassForward<'a>>),
    SassFunction(Box<'a, SassFunction<'a>>),
    SassImport(SassImportPrelude<'a>),
    SassInclude(Box<'a, SassInclude<'a>>),
    SassMixin(Box<'a, SassMixin<'a>>),
    SassUse(Box<'a, SassUse<'a>>),
    Scope(Box<'a, ScopePrelude<'a>>),
    ScrollTimeline(InterpolableIdent<'a>),
    Supports(SupportsCondition<'a>),
    Unknown(Box<'a, UnknownAtRulePrelude<'a>>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct AttributeSelector<'a> {
    pub span: Span,
    pub name: WqName<'a>,
    pub matcher: Option<AttributeSelectorMatcher>,
    pub value: Option<AttributeSelectorValue<'a>>,
    pub modifier: Option<AttributeSelectorModifier<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct AttributeSelectorMatcher {
    pub span: Span,
    pub kind: AttributeSelectorMatcherKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum AttributeSelectorMatcherKind {
    /// `=`
    Exact,
    /// `~=`
    MatchWord,
    /// `|=`
    ExactOrPrefixThenHyphen,
    /// `^=`
    Prefix,
    /// `$=`
    Suffix,
    /// `*=`
    Substring,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct AttributeSelectorModifier<'a> {
    pub span: Span,
    pub ident: InterpolableIdent<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum AttributeSelectorValue<'a> {
    Ident(InterpolableIdent<'a>),
    Str(InterpolableStr<'a>),
    Number(Number),
    Dimension(Dimension<'a>),
    Percentage(Percentage),
    LessEscapedStr(LessEscapedStr<'a>),
    TokenSeq(TokenSeq<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct BracketBlock<'a> {
    pub span: Span,
    pub value: &'a [ComponentValue<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Calc<'a> {
    pub span: Span,
    pub left: Box<'a, ComponentValue<'a>>,
    pub op: CalcOperator,
    pub right: Box<'a, ComponentValue<'a>>,
}

/// `( <calc-sum> )` inside a math function: the parens are kept so a redundant pair (`((a + b))`) survives.
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CalcParenthesized<'a> {
    pub span: Span,
    pub expr: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CalcOperator {
    pub span: Span,
    pub kind: CalcOperatorKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum CalcOperatorKind {
    Plus,
    Minus,
    Multiply,
    Division,
    /// Sass modulo (`%`) inside a math function's arguments (`max(1px, 7px % 4)`).
    Modulo,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ClassSelector<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ColorProfilePrelude<'a> {
    DashedIdent(InterpolableIdent<'a>),
    DeviceCmyk(Ident<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Combinator {
    pub span: Span,
    pub kind: CombinatorKind,
}

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum CombinatorKind {
    /// ` `
    Descendant,
    /// `+`
    NextSibling,
    /// `>`
    Child,
    /// `~`
    LaterSibling,
    /// `||`
    Column,
    /// `/deep/` (deprecated shadow-piercing descendant)
    Deep,
    /// Any other `/name/` (`/shadow/`): less.js's slashed combinator
    Slashed,
    /// `^` (deprecated shadow child)
    ShadowChild,
    /// `^^` (deprecated shadow descendant)
    ShadowDescendant,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ComplexSelector<'a> {
    pub span: Span,
    pub children: &'a [ComplexSelectorChild<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ComplexSelectorChild<'a> {
    CompoundSelector(CompoundSelector<'a>),
    Combinator(Combinator),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ComponentValue<'a> {
    BracketBlock(BracketBlock<'a>),
    Calc(Calc<'a>),
    CalcParenthesized(CalcParenthesized<'a>),
    Delimiter(Delimiter),
    Dimension(Dimension<'a>),
    Function(Function<'a>),
    HexColor(HexColor<'a>),
    IdSelector(IdSelector<'a>),
    ImportantAnnotation(ImportantAnnotation<'a>),
    InterpolableIdent(InterpolableIdent<'a>),
    InterpolableStr(InterpolableStr<'a>),
    LayerName(LayerName<'a>),
    LessAnonymousMixin(Box<'a, LessAnonymousMixin<'a>>),
    LessBinaryOperation(LessBinaryOperation<'a>),
    LessCondition(Box<'a, LessCondition<'a>>),
    LessDetachedRuleset(LessDetachedRuleset<'a>),
    LessEscapedStr(LessEscapedStr<'a>),
    LessJavaScriptSnippet(LessJavaScriptSnippet<'a>),
    LessList(LessList<'a>),
    LessMixinCall(Box<'a, LessMixinCall<'a>>),
    LessNamespaceValue(Box<'a, LessNamespaceValue<'a>>),
    LessVariableCall(LessVariableCall<'a>),
    LessNegativeValue(LessNegativeValue<'a>),
    LessParenthesizedOperation(LessParenthesizedOperation<'a>),
    LessPercentKeyword(LessPercentKeyword),
    LessPropertyVariable(LessPropertyVariable<'a>),
    LessVariable(LessVariable<'a>),
    LessVariableVariable(LessVariableVariable<'a>),
    Number(Number),
    Percentage(Percentage),
    Placeholder(Placeholder<'a>),
    PostcssSimpleVar(PostcssSimpleVar<'a>),
    Ratio(Ratio),
    SassArbitraryArgument(SassArbitraryArgument<'a>),
    SassBinaryExpression(SassBinaryExpression<'a>),
    SassKeywordArgument(Box<'a, SassKeywordArgument<'a>>),
    SassList(SassList<'a>),
    SassMap(SassMap<'a>),
    SassQualifiedName(Box<'a, SassQualifiedName<'a>>),
    SassNestingDeclaration(SassNestingDeclaration<'a>),
    SassParenthesizedExpression(SassParenthesizedExpression<'a>),
    SassParentSelector(NestingSelector<'a>),
    SassUnaryExpression(SassUnaryExpression<'a>),
    SassVariable(SassVariable<'a>),
    TokenWithSpan(TokenWithSpan<'a>),
    UnicodeRange(Box<'a, UnicodeRange<'a>>),
    Url(Box<'a, Url<'a>>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ComponentValues<'a> {
    pub span: Span,
    pub values: &'a [ComponentValue<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CompoundSelector<'a> {
    pub span: Span,
    pub children: &'a [SimpleSelector<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CompoundSelectorList<'a> {
    pub span: Span,
    pub selectors: &'a [CompoundSelector<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ContainerCondition<'a> {
    pub span: Span,
    pub conditions: &'a [ContainerConditionKind<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ContainerConditionKind<'a> {
    QueryInParens(QueryInParens<'a>),
    And(ContainerConditionAnd<'a>),
    Or(ContainerConditionOr<'a>),
    Not(ContainerConditionNot<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ContainerConditionAnd<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub query_in_parens: QueryInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ContainerConditionNot<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub query_in_parens: QueryInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ContainerConditionOr<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub query_in_parens: QueryInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ContainerPrelude<'a> {
    pub span: Span,
    pub name: Option<InterpolableIdent<'a>>,
    pub condition: Option<ContainerCondition<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CustomMedia<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub value: CustomMediaValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum CustomMediaValue<'a> {
    MediaQueryList(MediaQueryList<'a>),
    True(Ident<'a>),
    False(Ident<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CustomSelector<'a> {
    pub span: Span,
    pub prefix_arg: Option<CustomSelectorArg<'a>>,
    pub name: Ident<'a>,
    pub args: Option<CustomSelectorArgs<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CustomSelectorArg<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CustomSelectorArgs<'a> {
    pub span: Span,
    pub args: &'a [CustomSelectorArg<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct CustomSelectorPrelude<'a> {
    pub span: Span,
    pub custom_selector: CustomSelector<'a>,
    pub selector: SelectorList<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Declaration<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    /// Scss / Less only: the name has the IE `*` hack prefix (`*color: red`).
    /// In Css the sigil is part of the postcss property name (AGENTS.md "Acceptance").
    pub name_prefix: bool,
    /// The name has a glued `*` suffix (Tailwind's `--color-*: initial`).
    pub name_suffix: bool,
    pub colon_span: Span,
    pub value: &'a [ComponentValue<'a>],
    /// The typed `<declaration-value>` grammar did not read all of `value`,
    /// so it is the raw token run: a custom property or `progid:` filter
    /// (any syntax; Scss reads a custom property as text like dart-sass),
    /// or Css's `<any-value>` fallback for a normal property.
    pub value_is_raw: bool,
    pub important: Option<Box<'a, ImportantAnnotation<'a>>>,
    pub less_property_merge: Option<LessPropertyMerge>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Delimiter {
    pub span: Span,
    pub kind: DelimiterKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum DelimiterKind {
    Comma,
    Solidus,
    Semicolon,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Dimension<'a> {
    pub span: Span,
    pub value: Number,
    pub unit: Ident<'a>,
    pub kind: DimensionKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum DimensionKind {
    Length,
    Angle,
    Duration,
    Frequency,
    Resolution,
    Flex,
    Unknown,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct DocumentPrelude<'a> {
    pub span: Span,
    pub matchers: &'a [DocumentPreludeMatcher<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum DocumentPreludeMatcher<'a> {
    Url(Url<'a>),
    Function(Function<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum FontFamilyName<'a> {
    Str(InterpolableStr<'a>),
    Unquoted(UnquotedFontFamilyName<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Function<'a> {
    pub span: Span,
    pub name: FunctionName<'a>,
    pub args: &'a [ComponentValue<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum FunctionName<'a> {
    Ident(InterpolableIdent<'a>),
    SassQualifiedName(Box<'a, SassQualifiedName<'a>>),
    LessListFunction(LessListFunction),
    LessFormatFunction(LessFormatFunction),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct HexColor<'a> {
    pub span: Span,
    pub value: &'a str,
    pub raw: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Ident<'a> {
    pub span: Span,
    pub name: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ImportPrelude<'a> {
    pub span: Span,
    pub href: ImportPreludeHref<'a>,
    pub layer: Option<ImportPreludeLayer<'a>>,
    pub supports: Option<ImportPreludeSupports<'a>>,
    pub media: Option<MediaQueryList<'a>>,
    /// Import modifiers that don't fit the `layer()`/`supports()`/media-query
    /// grammar, kept as raw component values — reference compilers accept an
    /// arbitrary mix of idents, functions, and parens here, and a comma may
    /// even chain further imports (`@import "a" b c(d), "e" supports(f: g);`).
    /// When present, `layer`/`supports`/`media` are `None` and the whole
    /// post-URL tail lives here.
    pub modifiers: Option<ComponentValues<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ImportPreludeHref<'a> {
    Str(InterpolableStr<'a>),
    Url(Url<'a>),
    /// Sass only: `url(...)` whose content is not a parsable URL but is
    /// valid SassScript, e.g. `@import url($dir+"/path");`.
    Function(Function<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ImportPreludeLayer<'a> {
    Empty(Ident<'a>),
    WithName(Function<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ImportPreludeSupports<'a> {
    pub span: Span,
    pub kind: ImportPreludeSupportsKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ImportPreludeSupportsKind<'a> {
    SupportsCondition(SupportsCondition<'a>),
    Declaration(Declaration<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum InterpolableIdent<'a> {
    Literal(Ident<'a>),
    SassInterpolated(Box<'a, SassInterpolatedIdent<'a>>),
    LessInterpolated(Box<'a, LessInterpolatedIdent<'a>>),
    Placeholder(Box<'a, Placeholder<'a>>),
}

impl InterpolableIdent<'_> {
    /// A custom-property name: the decoded name starts with `--`.
    /// Sass interpolation may follow that static prefix (`--#{$name}`),
    /// which is how dart-sass classifies it too.
    pub fn is_custom_property(&self) -> bool {
        match self {
            Self::Literal(ident) => ident.name.starts_with("--"),
            Self::SassInterpolated(ident) => matches!(
                ident.elements.first(),
                Some(SassInterpolatedIdentElement::Static(part)) if part.value.starts_with("--")
            ),
            Self::LessInterpolated(_) | Self::Placeholder(_) => false,
        }
    }

    /// Whether a css-in-js placeholder is (part of) the ident.
    pub fn has_placeholder(&self) -> bool {
        match self {
            Self::Placeholder(_) => true,
            Self::SassInterpolated(ident) => ident
                .elements
                .iter()
                .any(|element| matches!(element, SassInterpolatedIdentElement::Placeholder(_))),
            Self::Literal(_) | Self::LessInterpolated(_) => false,
        }
    }
}

/// An atomic backtick-delimited template placeholder node carrying the parsed decimal index.
///
/// See [`ParserOptions::template_placeholder`](crate::config::ParserOptions).
/// Appears in value, selector, and statement positions
/// where a downstream formatter substitutes interpolations.
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Placeholder<'a> {
    pub span: Span,
    pub index: u32,
    /// An ident-continuation run glued directly after the placeholder
    /// (`` `oxfmt_css_0`px `` -> index 0, suffix `"px"`), empty when none.
    /// Mirrors `#{$x}px` being a single identifier rather than two tokens.
    pub suffix: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct InterpolableIdentStaticPart<'a> {
    pub span: Span,
    pub value: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum InterpolableStr<'a> {
    Literal(Str<'a>),
    SassInterpolated(SassInterpolatedStr<'a>),
    LessInterpolated(LessInterpolatedStr<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct InterpolableStrStaticPart<'a> {
    pub span: Span,
    pub value: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct InterpolableUrlStaticPart<'a> {
    pub span: Span,
    pub value: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct IdSelector<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ImportantAnnotation<'a> {
    pub span: Span,
    pub ident: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct KeyframeBlock<'a> {
    pub span: Span,
    pub selectors: &'a [KeyframeSelector<'a>],
    pub comma_spans: &'a [Span],
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum KeyframeSelector<'a> {
    Ident(InterpolableIdent<'a>),
    Percentage(Percentage),
    TimelineRange(KeyframeTimelineRange<'a>),
}

/// A scroll-driven animations keyframe selector: `<timeline-range-name>
/// <percentage>` (`entry 0%`, `exit-crossing 100%`).
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct KeyframeTimelineRange<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub percentage: Percentage,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum KeyframesName<'a> {
    Ident(InterpolableIdent<'a>),
    Str(InterpolableStr<'a>),
    LessVariable(LessVariable<'a>),
    LessEscapedStr(LessEscapedStr<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LanguageRange<'a> {
    Str(InterpolableStr<'a>),
    Ident(InterpolableIdent<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LanguageRangeList<'a> {
    pub span: Span,
    pub ranges: &'a [LanguageRange<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LayerName<'a> {
    pub span: Span,
    pub idents: &'a [InterpolableIdent<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LayerNames<'a> {
    pub span: Span,
    pub names: &'a [LayerName<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessBinaryCondition<'a> {
    pub span: Span,
    pub left: Box<'a, LessCondition<'a>>,
    pub op: LessBinaryConditionOperator,
    pub right: Box<'a, LessCondition<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessBinaryConditionOperator {
    pub span: Span,
    pub kind: LessBinaryConditionOperatorKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum LessBinaryConditionOperatorKind {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Equal,
    EqualOrGreaterThan,
    EqualOrLessThan,
    And,
    Or,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessAnonymousMixin<'a> {
    pub span: Span,
    pub params: LessMixinParameters<'a>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessBinaryOperation<'a> {
    pub span: Span,
    pub left: Box<'a, ComponentValue<'a>>,
    pub op: LessOperationOperator,
    pub right: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessCondition<'a> {
    Binary(LessBinaryCondition<'a>),
    Negated(LessNegatedCondition<'a>),
    Parenthesized(LessParenthesizedCondition<'a>),
    Value(ComponentValue<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessConditionalQualifiedRule<'a> {
    pub span: Span,
    pub selector: SelectorList<'a>,
    pub guard: LessConditions<'a>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessConditions<'a> {
    pub span: Span,
    pub conditions: &'a [LessCondition<'a>],
    pub when_span: Span,
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessDetachedRuleset<'a> {
    pub span: Span,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessEscapedStr<'a> {
    pub span: Span,
    pub str: Str<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessExtend<'a> {
    pub span: Span,
    pub selector: ComplexSelector<'a>,
    pub all: Option<Ident<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessExtendList<'a> {
    pub span: Span,
    pub elements: &'a [LessExtend<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessExtendRule<'a> {
    pub span: Span,
    pub nesting_selector: NestingSelector<'a>,
    pub name_of_extend: Ident<'a>,
    pub extend: LessExtendList<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessFormatFunction {
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessImportOptions<'a> {
    pub span: Span,
    pub names: &'a [Ident<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessImportPrelude<'a> {
    pub span: Span,
    pub href: ImportPreludeHref<'a>,
    pub options: LessImportOptions<'a>,
    pub media: Option<MediaQueryList<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessInterpolatedIdent<'a> {
    pub span: Span,
    pub elements: &'a [LessInterpolatedIdentElement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessInterpolatedIdentElement<'a> {
    Variable(LessVariableInterpolation<'a>),
    Property(LessPropertyInterpolation<'a>),
    Static(InterpolableIdentStaticPart<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessInterpolatedStr<'a> {
    pub span: Span,
    pub elements: &'a [LessInterpolatedStrElement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessInterpolatedStrElement<'a> {
    Variable(LessVariableInterpolation<'a>),
    Property(LessPropertyInterpolation<'a>),
    Static(InterpolableStrStaticPart<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessJavaScriptSnippet<'a> {
    pub span: Span,
    pub code: &'a str,
    pub raw: &'a str,
    pub escaped: bool,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessList<'a> {
    pub span: Span,
    pub elements: &'a [ComponentValue<'a>],
    pub comma_spans: Option<&'a [Span]>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessListFunction {
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessLookup<'a> {
    pub span: Span,
    pub name: Option<LessLookupName<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessLookupName<'a> {
    LessVariable(LessVariable<'a>),
    LessVariableVariable(LessVariableVariable<'a>),
    LessPropertyVariable(LessPropertyVariable<'a>),
    LessPropertyInterpolation(LessPropertyInterpolation<'a>),
    Ident(Ident<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessLookups<'a> {
    pub span: Span,
    pub lookups: &'a [LessLookup<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessMixinArgument<'a> {
    Named(LessMixinNamedArgument<'a>),
    Value(ComponentValue<'a>),
    Variadic(LessMixinVariadicArgument<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinArguments<'a> {
    pub span: Span,
    pub args: &'a [LessMixinArgument<'a>],
    pub is_comma_separated: bool,
    pub separator_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinCall<'a> {
    pub span: Span,
    pub callee: LessMixinCallee<'a>,
    pub args: Option<LessMixinArguments<'a>>,
    pub important: Option<ImportantAnnotation<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinCallee<'a> {
    pub span: Span,
    pub children: &'a [LessMixinCalleeChild<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinCalleeChild<'a> {
    pub span: Span,
    pub name: LessMixinName<'a>,
    pub combinator: Option<Combinator>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinDefinition<'a> {
    pub span: Span,
    pub name: LessMixinName<'a>,
    pub params: LessMixinParameters<'a>,
    pub guard: Option<LessConditions<'a>>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessMixinName<'a> {
    ClassSelector(ClassSelector<'a>),
    IdSelector(IdSelector<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinNamedArgument<'a> {
    pub span: Span,
    pub name: LessMixinParameterName<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinNamedParameter<'a> {
    pub span: Span,
    pub name: LessMixinParameterName<'a>,
    pub value: Option<LessMixinNamedParameterDefaultValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinNamedParameterDefaultValue<'a> {
    pub span: Span,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessMixinParameter<'a> {
    Named(LessMixinNamedParameter<'a>),
    Unnamed(LessMixinUnnamedParameter<'a>),
    Variadic(LessMixinVariadicParameter<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinParameters<'a> {
    pub span: Span,
    pub params: &'a [LessMixinParameter<'a>],
    pub is_comma_separated: bool,
    pub separator_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessMixinParameterName<'a> {
    Variable(LessVariable<'a>),
    PropertyVariable(LessPropertyVariable<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinUnnamedParameter<'a> {
    pub span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinVariadicArgument<'a> {
    pub span: Span,
    pub name: LessMixinParameterName<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessMixinVariadicParameter<'a> {
    pub span: Span,
    pub name: Option<LessMixinParameterName<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessNamespaceValue<'a> {
    pub span: Span,
    pub callee: LessNamespaceValueCallee<'a>,
    pub lookups: LessLookups<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessNamespaceValueCallee<'a> {
    LessMixinCall(LessMixinCall<'a>),
    LessVariable(LessVariable<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessNegatedCondition<'a> {
    pub span: Span,
    pub condition: Box<'a, LessCondition<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessNegativeValue<'a> {
    pub span: Span,
    pub value: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessOperationOperator {
    pub span: Span,
    pub kind: LessOperationOperatorKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum LessOperationOperatorKind {
    Multiply,
    Division,
    /// `./`, the explicit division of `math=parens-division`
    DotDivision,
    Plus,
    Minus,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessParenthesizedCondition<'a> {
    pub span: Span,
    pub condition: Box<'a, LessCondition<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessParenthesizedOperation<'a> {
    pub span: Span,
    pub operation: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessPercentKeyword {
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessPlugin<'a> {
    pub span: Span,
    pub path: LessPluginPath<'a>,
    pub args: Option<TokenSeq<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum LessPluginPath<'a> {
    Str(Str<'a>),
    Url(Url<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessPropertyInterpolation<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessPropertyMerge {
    pub span: Span,
    pub kind: LessPropertyMergeKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum LessPropertyMergeKind {
    Comma,
    Space,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessPropertyVariable<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessVariable<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessVariableCall<'a> {
    pub span: Span,
    pub variable: LessVariable<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessVariableDeclaration<'a> {
    pub span: Span,
    pub name: LessVariable<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
    /// No typed value parsed, so `value` is the raw token run less.js `permissiveValue`
    /// keeps as text: `@{name}` substitutes it as written.
    pub value_is_raw: bool,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessVariableInterpolation<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct LessVariableVariable<'a> {
    pub span: Span,
    pub variable: LessVariable<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaAnd<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub media_in_parens: MediaInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaCondition<'a> {
    pub span: Span,
    pub conditions: &'a [MediaConditionKind<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaConditionAfterMediaType<'a> {
    pub span: Span,
    pub and: Ident<'a>,
    pub condition: MediaCondition<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum MediaConditionKind<'a> {
    MediaInParens(MediaInParens<'a>),
    And(MediaAnd<'a>),
    Or(MediaOr<'a>),
    Not(MediaNot<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum MediaFeature<'a> {
    Plain(Box<'a, MediaFeaturePlain<'a>>),
    Boolean(MediaFeatureBoolean<'a>),
    Range(Box<'a, MediaFeatureRange<'a>>),
    RangeInterval(Box<'a, MediaFeatureRangeInterval<'a>>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaFeatureComparison {
    pub span: Span,
    pub kind: MediaFeatureComparisonKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum MediaFeatureComparisonKind {
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Equal,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum MediaFeatureName<'a> {
    Ident(InterpolableIdent<'a>),
    PostcssSimpleVar(PostcssSimpleVar<'a>),
    SassVariable(SassVariable<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaFeatureBoolean<'a> {
    pub span: Span,
    pub name: MediaFeatureName<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaFeaturePlain<'a> {
    pub span: Span,
    pub name: MediaFeatureName<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaFeatureRange<'a> {
    pub span: Span,
    pub left: ComponentValue<'a>,
    pub comparison: MediaFeatureComparison,
    pub right: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaFeatureRangeInterval<'a> {
    pub span: Span,
    pub left: ComponentValue<'a>,
    pub left_comparison: MediaFeatureComparison,
    pub name: MediaFeatureName<'a>,
    pub right_comparison: MediaFeatureComparison,
    pub right: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaInParens<'a> {
    pub span: Span,
    pub kind: MediaInParensKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum MediaInParensKind<'a> {
    MediaCondition(MediaCondition<'a>),
    MediaFeature(Box<'a, MediaFeature<'a>>),
    GeneralEnclosed(TokenSeq<'a>),
    /// Sass interpolation or css-in-js placeholder standing for the whole `<media-in-parens>`,
    /// e.g. `@media screen and #{$query} {}`.
    Interpolation(InterpolableIdent<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaNot<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub media_in_parens: MediaInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaOr<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub media_in_parens: MediaInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum MediaQuery<'a> {
    ConditionOnly(MediaCondition<'a>),
    WithType(Box<'a, MediaQueryWithType<'a>>),
    Function(Function<'a>),
    LessVariable(LessVariable<'a>),
    LessNamespaceValue(Box<'a, LessNamespaceValue<'a>>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaQueryList<'a> {
    pub span: Span,
    pub queries: &'a [MediaQuery<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct MediaQueryWithType<'a> {
    pub span: Span,
    pub modifier: Option<Ident<'a>>,
    pub media_type: InterpolableIdent<'a>,
    pub condition: Option<MediaConditionAfterMediaType<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct NamespacePrelude<'a> {
    pub span: Span,
    pub prefix: Option<InterpolableIdent<'a>>,
    pub uri: NamespacePreludeUri<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum NamespacePreludeUri<'a> {
    Str(InterpolableStr<'a>),
    Url(Url<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct NestingSelector<'a> {
    pub span: Span,
    pub suffix: Option<InterpolableIdent<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct NsPrefix<'a> {
    pub span: Span,
    pub kind: Option<NsPrefixKind<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum NsPrefixKind<'a> {
    Ident(InterpolableIdent<'a>),
    Universal(NsPrefixUniversal),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct NsPrefixUniversal {
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Nth<'a> {
    pub span: Span,
    pub index: NthIndex<'a>,
    pub matcher: Option<NthMatcher<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum NthIndex<'a> {
    Odd(Ident<'a>),
    Even(Ident<'a>),
    Integer(Number),
    AnPlusB(AnPlusB),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct NthMatcher<'a> {
    pub span: Span,
    pub selector: Option<SelectorList<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Number {
    pub span: Span,
    pub value: f32,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PageSelector<'a> {
    pub span: Span,
    pub name: Option<InterpolableIdent<'a>>,
    pub pseudo: &'a [PseudoPage<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PageSelectorList<'a> {
    pub span: Span,
    pub selectors: &'a [PageSelector<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Percentage {
    pub span: Span,
    pub value: Number,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PostcssSimpleVar<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PostcssSimpleVarDeclaration<'a> {
    pub span: Span,
    pub name: PostcssSimpleVar<'a>,
    pub colon_span: Span,
    pub value: &'a [ComponentValue<'a>],
    /// The typed `<declaration-value>` grammar did not read all of `value`,
    /// so it is the raw token run used by postcss-simple-vars for textual substitution.
    pub value_is_raw: bool,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PseudoClassSelector<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub arg: Option<PseudoClassSelectorArg<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PseudoClassSelectorArg<'a> {
    pub span: Span,
    pub kind: PseudoClassSelectorArgKind<'a>,
    pub l_paren: Span,
    pub r_paren: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum PseudoClassSelectorArgKind<'a> {
    CompoundSelectorList(CompoundSelectorList<'a>),
    Ident(InterpolableIdent<'a>),
    LanguageRangeList(LanguageRangeList<'a>),
    Nth(Nth<'a>),
    Number(Number),
    RelativeSelectorList(RelativeSelectorList<'a>),
    SelectorList(SelectorList<'a>),
    LessExtendList(LessExtendList<'a>),
    TokenSeq(TokenSeq<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PseudoElementSelector<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub arg: Option<PseudoElementSelectorArg<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PseudoElementSelectorArg<'a> {
    pub span: Span,
    pub kind: PseudoElementSelectorArgKind<'a>,
    pub l_paren: Span,
    pub r_paren: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum PseudoElementSelectorArgKind<'a> {
    CompoundSelector(CompoundSelector<'a>),
    CompoundSelectorList(CompoundSelectorList<'a>),
    Ident(InterpolableIdent<'a>),
    IdentList(IdentList<'a>),
    TokenSeq(TokenSeq<'a>),
}

/// A space-separated `<ident>+` list, e.g. the argument of `::part(tab active)`
/// (CSS Shadow Parts).
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct IdentList<'a> {
    pub span: Span,
    pub idents: &'a [InterpolableIdent<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct PseudoPage<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    /// The raw argument of a functional pseudo-page, e.g. `g` in
    /// `@page::slot(g)` (CSS Template Layout).
    pub arg: Option<TokenSeq<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct QualifiedRule<'a> {
    pub span: Span,
    pub selector: SelectorList<'a>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct QueryInParens<'a> {
    pub span: Span,
    pub kind: QueryInParensKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum QueryInParensKind<'a> {
    ContainerCondition(ContainerCondition<'a>),
    SizeFeature(Box<'a, MediaFeature<'a>>),
    StyleQuery(StyleQuery<'a>),
    ScrollState(Box<'a, MediaFeature<'a>>),
    GeneralEnclosed(TokenSeq<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Ratio {
    pub span: Span,
    pub numerator: Number,
    pub solidus_span: Span,
    pub denominator: Number,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct RelativeSelector<'a> {
    pub span: Span,
    pub combinator: Option<Combinator>,
    pub complex_selector: ComplexSelector<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct RelativeSelectorList<'a> {
    pub span: Span,
    pub selectors: &'a [RelativeSelector<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassArbitraryArgument<'a> {
    pub span: Span,
    pub value: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassArbitraryParameter<'a> {
    pub span: Span,
    pub name: SassVariable<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassAtRoot<'a> {
    pub span: Span,
    pub kind: SassAtRootKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassAtRootKind<'a> {
    Selector(SelectorList<'a>),
    Query(SassAtRootQuery<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassAtRootQuery<'a> {
    pub span: Span,
    pub modifier: SassAtRootQueryModifier,
    pub colon_span: Span,
    /// space-separated rule names
    pub rules: &'a [SassAtRootQueryRule<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassAtRootQueryModifier {
    pub span: Span,
    pub kind: SassAtRootQueryModifierKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum SassAtRootQueryModifierKind {
    With,
    Without,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassAtRootQueryRule<'a> {
    Ident(InterpolableIdent<'a>),
    Str(InterpolableStr<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassBinaryExpression<'a> {
    pub span: Span,
    pub left: Box<'a, ComponentValue<'a>>,
    pub op: SassBinaryOperator,
    pub right: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassBinaryOperator {
    pub span: Span,
    pub kind: SassBinaryOperatorKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum SassBinaryOperatorKind {
    Multiply,
    Division,
    Modulo,
    Plus,
    Minus,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    EqualsEquals,
    ExclamationEquals,
    And,
    Or,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassConditionalClause<'a> {
    pub span: Span,
    pub condition: ComponentValue<'a>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassContent<'a> {
    pub span: Span,
    pub args: &'a [ComponentValue<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassEach<'a> {
    pub span: Span,
    pub bindings: &'a [SassVariable<'a>],
    pub comma_spans: &'a [Span],
    pub in_span: Span,
    pub expr: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassExtend<'a> {
    pub span: Span,
    pub selectors: CompoundSelectorList<'a>,
    pub optional: Option<SassFlag<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassFlag<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassFor<'a> {
    pub span: Span,
    pub binding: SassVariable<'a>,
    pub from_span: Span,
    pub start: ComponentValue<'a>,
    pub end: ComponentValue<'a>,
    pub boundary: SassForBoundary,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassForBoundary {
    pub span: Span,
    pub kind: SassForBoundaryKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum SassForBoundaryKind {
    Inclusive,
    Exclusive,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassForward<'a> {
    pub span: Span,
    pub path: InterpolableStr<'a>,
    pub prefix: Option<SassForwardPrefix<'a>>,
    pub visibility: Option<SassForwardVisibility<'a>>,
    pub config: Option<SassModuleConfig<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassForwardMember<'a> {
    Ident(Ident<'a>),
    Variable(SassVariable<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassForwardPrefix<'a> {
    pub span: Span,
    pub as_span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassForwardVisibility<'a> {
    pub span: Span,
    pub modifier: SassForwardVisibilityModifier,
    pub members: &'a [SassForwardMember<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassForwardVisibilityModifier {
    pub span: Span,
    pub kind: SassForwardVisibilityModifierKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum SassForwardVisibilityModifierKind {
    Hide,
    Show,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassFunction<'a> {
    pub span: Span,
    pub name: Ident<'a>,
    pub parameters: SassParameters<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassIfAtRule<'a> {
    pub span: Span,
    pub if_clause: SassConditionalClause<'a>,
    pub else_if_clauses: &'a [SassConditionalClause<'a>],
    pub else_clause: Option<SimpleBlock<'a>>,
    pub else_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassImportPrelude<'a> {
    pub span: Span,
    pub paths: &'a [Str<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassInclude<'a> {
    pub span: Span,
    pub name: FunctionName<'a>,
    pub arguments: Option<SassIncludeArgs<'a>>,
    pub content_block_params: Option<SassIncludeContentBlockParams<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassIncludeArgs<'a> {
    pub span: Span,
    pub args: &'a [ComponentValue<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassIncludeContentBlockParams<'a> {
    pub span: Span,
    pub using_span: Span,
    pub params: SassParameters<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassInterpolatedIdent<'a> {
    pub span: Span,
    pub elements: &'a [SassInterpolatedIdentElement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassInterpolatedIdentElement<'a> {
    Expression(SassInterpolation<'a>),
    Static(InterpolableIdentStaticPart<'a>),
    /// A css-in-js placeholder interpolated like `#{}` (`x-${a}`, `${a}-${b}`).
    Placeholder(Placeholder<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassInterpolatedStr<'a> {
    pub span: Span,
    pub elements: &'a [SassInterpolatedStrElement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassInterpolatedStrElement<'a> {
    Expression(SassInterpolation<'a>),
    Static(InterpolableStrStaticPart<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassInterpolatedUrl<'a> {
    pub span: Span,
    pub elements: &'a [SassInterpolatedUrlElement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassInterpolatedUrlElement<'a> {
    Expression(SassInterpolation<'a>),
    Static(InterpolableUrlStaticPart<'a>),
}

/// One `#{ <expression> }` of an interpolated ident, string or url:
/// `span` covers `#{` through `}`, so the comments around `expr` inside the braces are bounded by it.
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassInterpolation<'a> {
    pub expr: ComponentValue<'a>,
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassKeywordArgument<'a> {
    pub span: Span,
    pub name: SassVariable<'a>,
    pub colon_span: Span,
    pub value: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassList<'a> {
    pub span: Span,
    pub elements: &'a [ComponentValue<'a>],
    pub comma_spans: Option<&'a [Span]>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassMap<'a> {
    pub span: Span,
    pub items: &'a [SassMapItem<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassMapItem<'a> {
    pub span: Span,
    pub key: ComponentValue<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassMixin<'a> {
    pub span: Span,
    pub name: Ident<'a>,
    pub parameters: Option<SassParameters<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassModuleConfig<'a> {
    pub span: Span,
    pub with_span: Span,
    pub lparen_span: Span,
    pub items: &'a [SassModuleConfigItem<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassModuleConfigItem<'a> {
    pub span: Span,
    pub variable: SassVariable<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
    pub flags: &'a [SassFlag<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassModuleMemberName<'a> {
    Ident(Ident<'a>),
    Variable(SassVariable<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassNestingDeclaration<'a> {
    pub span: Span,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassParameter<'a> {
    pub span: Span,
    pub name: SassVariable<'a>,
    pub default_value: Option<SassParameterDefaultValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassParameterDefaultValue<'a> {
    pub span: Span,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassParameters<'a> {
    pub span: Span,
    pub params: &'a [SassParameter<'a>],
    pub arbitrary_param: Option<SassArbitraryParameter<'a>>,
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassParenthesizedExpression<'a> {
    pub span: Span,
    pub expr: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassPlaceholderSelector<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassQualifiedName<'a> {
    pub span: Span,
    pub module: Ident<'a>,
    pub member: SassModuleMemberName<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassUnaryExpression<'a> {
    pub span: Span,
    pub op: SassUnaryOperator,
    pub expr: Box<'a, ComponentValue<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassUnaryOperator {
    pub span: Span,
    pub kind: SassUnaryOperatorKind,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
pub enum SassUnaryOperatorKind {
    Plus,
    Minus,
    Not,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassUnnamedNamespace {
    pub span: Span,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassUse<'a> {
    pub span: Span,
    pub path: InterpolableStr<'a>,
    pub namespace: Option<SassUseNamespace<'a>>,
    pub config: Option<SassModuleConfig<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassUseNamespace<'a> {
    pub span: Span,
    pub as_span: Span,
    pub kind: SassUseNamespaceKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SassUseNamespaceKind<'a> {
    Named(Ident<'a>),
    Unnamed(SassUnnamedNamespace),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassVariable<'a> {
    pub span: Span,
    pub name: Ident<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SassVariableDeclaration<'a> {
    pub span: Span,
    pub namespace: Option<Ident<'a>>,
    pub name: SassVariable<'a>,
    pub colon_span: Span,
    pub value: ComponentValue<'a>,
    pub flags: &'a [SassFlag<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ScopeEnd<'a> {
    pub span: Span,
    pub to_span: Span,
    pub lparen_span: Span,
    pub selector: Option<SelectorList<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum ScopePrelude<'a> {
    StartOnly(ScopeStart<'a>),
    EndOnly(ScopeEnd<'a>),
    Both(ScopeStartWithEnd<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ScopeStart<'a> {
    pub span: Span,
    pub selector: Option<SelectorList<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct ScopeStartWithEnd<'a> {
    pub span: Span,
    pub start: ScopeStart<'a>,
    pub end: ScopeEnd<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SelectorList<'a> {
    pub span: Span,
    pub selectors: &'a [ComplexSelector<'a>],
    pub comma_spans: &'a [Span],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SimpleBlock<'a> {
    pub span: Span,
    pub statements: &'a [Statement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SimpleSelector<'a> {
    Class(ClassSelector<'a>),
    Id(IdSelector<'a>),
    Type(TypeSelector<'a>),
    Attribute(Box<'a, AttributeSelector<'a>>),
    PseudoClass(Box<'a, PseudoClassSelector<'a>>),
    PseudoElement(Box<'a, PseudoElementSelector<'a>>),
    Nesting(NestingSelector<'a>),
    /// less.js accepts a percentage as a selector element, e.g. `@f: { 50% {} }`
    LessPercentage(Percentage),
    SassPlaceholder(SassPlaceholderSelector<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum Statement<'a> {
    AtRule(Box<'a, AtRule<'a>>),
    Declaration(Declaration<'a>),
    KeyframeBlock(KeyframeBlock<'a>),
    LessConditionalQualifiedRule(Box<'a, LessConditionalQualifiedRule<'a>>),
    LessExtendRule(Box<'a, LessExtendRule<'a>>),
    LessFunctionCall(Function<'a>),
    LessMixinCall(Box<'a, LessMixinCall<'a>>),
    LessMixinDefinition(Box<'a, LessMixinDefinition<'a>>),
    LessVariableCall(LessVariableCall<'a>),
    LessVariableDeclaration(Box<'a, LessVariableDeclaration<'a>>),
    Placeholder(Placeholder<'a>),
    PostcssSimpleVarDeclaration(Box<'a, PostcssSimpleVarDeclaration<'a>>),
    QualifiedRule(QualifiedRule<'a>),
    SassIfAtRule(Box<'a, SassIfAtRule<'a>>),
    SassVariableDeclaration(Box<'a, SassVariableDeclaration<'a>>),
    UnknownQualifiedRule(UnknownQualifiedRule<'a>),
    UnknownSassAtRule(Box<'a, UnknownSassAtRule<'a>>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Str<'a> {
    pub span: Span,
    pub value: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct StyleCondition<'a> {
    pub span: Span,
    pub conditions: &'a [StyleConditionKind<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum StyleConditionKind<'a> {
    StyleInParens(StyleInParens<'a>),
    And(StyleConditionAnd<'a>),
    Or(StyleConditionOr<'a>),
    Not(StyleConditionNot<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct StyleConditionAnd<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub style_in_parens: StyleInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct StyleConditionNot<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub style_in_parens: StyleInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct StyleConditionOr<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub style_in_parens: StyleInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct StyleInParens<'a> {
    pub span: Span,
    pub kind: StyleInParensKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum StyleInParensKind<'a> {
    Condition(StyleCondition<'a>),
    Feature(Declaration<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum StyleQuery<'a> {
    Condition(StyleCondition<'a>),
    Feature(Declaration<'a>),
    /// A bare `<custom-property-name>` existence test: `style(--theme)`
    /// (css-conditional-5 `<style-feature>`).
    FeatureName(InterpolableIdent<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Stylesheet<'a> {
    pub span: Span,
    pub statements: &'a [Statement<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsAnd<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub condition: SupportsInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsCondition<'a> {
    pub span: Span,
    pub conditions: &'a [SupportsConditionKind<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SupportsConditionKind<'a> {
    Not(SupportsNot<'a>),
    And(SupportsAnd<'a>),
    Or(SupportsOr<'a>),
    SupportsInParens(SupportsInParens<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsDecl<'a> {
    pub span: Span,
    pub decl: Declaration<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsInParens<'a> {
    pub span: Span,
    pub kind: SupportsInParensKind<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum SupportsInParensKind<'a> {
    SupportsCondition(SupportsCondition<'a>),
    Feature(Box<'a, SupportsDecl<'a>>),
    Selector(SelectorList<'a>),
    Function(Function<'a>),
    GeneralEnclosed(TokenSeq<'a>),
    /// Sass only: a lone interpolation as a condition operand,
    /// e.g. `@supports #{"(a: b)"} { ... }`.
    Interpolation(InterpolableIdent<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsNot<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub condition: SupportsInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct SupportsOr<'a> {
    pub span: Span,
    pub keyword: Ident<'a>,
    pub condition: SupportsInParens<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct TagNameSelector<'a> {
    pub span: Span,
    pub name: WqName<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct TokenSeq<'a> {
    pub span: Span,
    pub tokens: &'a [TokenWithSpan<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum TypeSelector<'a> {
    TagName(TagNameSelector<'a>),
    Universal(UniversalSelector<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UnicodeRange<'a> {
    pub span: Span,
    pub prefix: char,
    pub start: u32,
    pub start_raw: &'a str,
    pub end: u32,
    pub end_raw: Option<&'a str>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UniversalSelector<'a> {
    pub span: Span,
    pub prefix: Option<Box<'a, NsPrefix<'a>>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum UnknownAtRulePrelude<'a> {
    ComponentValue(ComponentValue<'a>),
    TokenSeq(TokenSeq<'a>),
}

/// A qualified rule whose prelude matches no selector grammar and is kept as raw tokens.
///
/// Either declaration-shaped (`sans: "Sans" { ... }`) or numeric-led (`50% { ... }` outside `@keyframes`).
/// See the `Parse` impl for the CSS Syntax algorithms; postcss keeps both shapes.
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UnknownQualifiedRule<'a> {
    pub span: Span,
    pub prelude: TokenSeq<'a>,
    pub block: SimpleBlock<'a>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UnknownSassAtRule<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub prelude: Option<UnknownAtRulePrelude<'a>>,
    pub block: Option<SimpleBlock<'a>>,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UnquotedFontFamilyName<'a> {
    pub span: Span,
    pub idents: &'a [InterpolableIdent<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct Url<'a> {
    pub span: Span,
    pub name: Ident<'a>,
    pub value: Option<UrlValue<'a>>,
    pub modifiers: &'a [UrlModifier<'a>],
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum UrlModifier<'a> {
    Ident(InterpolableIdent<'a>),
    Function(Function<'a>),
}

/// `)` is excluded
#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct UrlRaw<'a> {
    pub span: Span,
    pub value: &'a str,
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(untagged))]
pub enum UrlValue<'a> {
    Raw(UrlRaw<'a>),
    SassInterpolated(SassInterpolatedUrl<'a>),
    Str(InterpolableStr<'a>),
    LessEscapedStr(LessEscapedStr<'a>),
}

#[derive(Debug)]
#[cfg_attr(feature = "serialize", derive(Serialize))]
#[cfg_attr(feature = "serialize", serde(tag = "type", rename_all = "camelCase"))]
pub struct WqName<'a> {
    pub span: Span,
    pub name: InterpolableIdent<'a>,
    pub prefix: Option<Box<'a, NsPrefix<'a>>>,
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<Statement<'static>>() == 88);
    assert!(size_of::<Declaration<'static>>() == 88);
    assert!(size_of::<QualifiedRule<'static>>() == 72);
    assert!(size_of::<SimpleBlock<'static>>() == 24);
    assert!(size_of::<ComponentValue<'static>>() == 56);
    assert!(size_of::<Function<'static>>() == 56);
    assert!(size_of::<Dimension<'static>>() == 48);
    assert!(size_of::<Ident<'static>>() == 24);
    assert!(size_of::<InterpolableIdent<'static>>() == 32);
    assert!(size_of::<Number>() == 12);
    assert!(size_of::<Str<'static>>() == 24);
    assert!(size_of::<SelectorList<'static>>() == 40);
    assert!(size_of::<ComplexSelector<'static>>() == 24);
    assert!(size_of::<ComplexSelectorChild<'static>>() == 24);
    assert!(size_of::<CompoundSelector<'static>>() == 24);
    assert!(size_of::<SimpleSelector<'static>>() == 56);
    assert!(size_of::<MediaQuery<'static>>() == 56);
    assert!(size_of::<MediaFeature<'static>>() == 48);
};

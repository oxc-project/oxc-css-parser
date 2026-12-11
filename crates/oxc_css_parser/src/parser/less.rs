use super::{
    Parser,
    state::{LESS_CTX_ALLOW_DIV, LESS_CTX_CUSTOM_PROPERTY, ParserState, QualifiedRuleContext},
};
use crate::{
    Parse,
    ast::*,
    config::Syntax,
    error::{Error, ErrorKind, PResult},
    pos::Span,
    tokenizer::{Token, TokenWithSpan, compact_offset},
    util,
};
use std::mem;

const PRECEDENCE_AND: u8 = 2;
const PRECEDENCE_OR: u8 = 1;

const PRECEDENCE_MULTIPLY: u8 = 2;
const PRECEDENCE_PLUS: u8 = 1;

impl<'a> Parser<'a> {
    // A guard condition: <condition> [ [ and | or ] <condition> ]*  (right-assoc)
    // https://lesscss.org/features/#mixin-guards-feature
    pub(super) fn parse_less_condition(
        &mut self,
        needs_parens: bool,
    ) -> PResult<LessCondition<'a>> {
        self.parse_less_condition_recursively(needs_parens, 0)
    }

    // <condition-atom> = <value> [ <comparison> <value> ]?
    // <comparison> = '>' | '>=' | '<' | '<=' | '=' | '=<' | '=>'
    fn parse_less_condition_atom(&mut self) -> PResult<LessCondition<'a>> {
        let left =
            self.parse_less_operation(/* allow_mixin_call */ false).map(LessCondition::Value)?;

        let op = match &self.cursor.peek()?.token {
            Token::GreaterThan(..) => LessBinaryConditionOperator {
                kind: LessBinaryConditionOperatorKind::GreaterThan,
                span: self.cursor.bump()?.span,
            },
            Token::GreaterThanEqual(..) => LessBinaryConditionOperator {
                kind: LessBinaryConditionOperatorKind::GreaterThanOrEqual,
                span: self.cursor.bump()?.span,
            },
            Token::LessThan(..) => LessBinaryConditionOperator {
                kind: LessBinaryConditionOperatorKind::LessThan,
                span: self.cursor.bump()?.span,
            },
            Token::LessThanEqual(..) => LessBinaryConditionOperator {
                kind: LessBinaryConditionOperatorKind::LessThanOrEqual,
                span: self.cursor.bump()?.span,
            },
            Token::Equal(..) => {
                let eq_span = self.cursor.bump()?.span;
                match self.cursor.peek()? {
                    TokenWithSpan { token: Token::GreaterThan(..), span: gt_span }
                        if eq_span.end == gt_span.start =>
                    {
                        LessBinaryConditionOperator {
                            kind: LessBinaryConditionOperatorKind::EqualOrGreaterThan,
                            span: Span { start: eq_span.start, end: self.cursor.bump()?.span.end },
                        }
                    }
                    TokenWithSpan { token: Token::LessThan(..), span: lt_span }
                        if eq_span.end == lt_span.start =>
                    {
                        LessBinaryConditionOperator {
                            kind: LessBinaryConditionOperatorKind::EqualOrLessThan,
                            span: Span { start: eq_span.start, end: self.cursor.bump()?.span.end },
                        }
                    }
                    _ => LessBinaryConditionOperator {
                        kind: LessBinaryConditionOperatorKind::Equal,
                        span: eq_span,
                    },
                }
            }
            _ => return Ok(left),
        };

        let right =
            self.parse_less_operation(/* allow_mixin_call */ false).map(LessCondition::Value)?;

        let span = Span { start: left.span().start, end: right.span().end };
        Ok(LessCondition::Binary(LessBinaryCondition {
            left: self.alloc(left),
            op,
            right: self.alloc(right),
            span,
        }))
    }

    /// The parenthesized part of a guard condition, after its `(` was
    /// consumed: guards are math mode (`when (8+(5-1) < 13)`). Returns the
    /// condition and the `)`'s end offset.
    fn parse_less_guard_paren_condition(
        &mut self,
        needs_parens: bool,
    ) -> PResult<(LessCondition<'a>, u32)> {
        let condition = self
            .with_state(ParserState {
                less_ctx: self.state.less_ctx | LESS_CTX_ALLOW_DIV,
                ..self.state.clone()
            })
            .parse_less_condition_inside_parens(needs_parens)?;
        let (_, Span { end, .. }) = self.cursor.expect_r_paren()?;
        Ok((condition, end))
    }

    // A guard operand inside `( … )`: a nested <condition> or a <condition-atom>.
    fn parse_less_condition_inside_parens(
        &mut self,
        needs_parens: bool,
    ) -> PResult<LessCondition<'a>> {
        self.try_parse(|parser| {
            let condition = parser.parse_less_condition(needs_parens);
            match &condition {
                Ok(LessCondition::Parenthesized(LessParenthesizedCondition {
                    condition: inner_condition,
                    span,
                })) => match &**inner_condition {
                    LessCondition::Value(ComponentValue::LessBinaryOperation(..))
                        if matches!(
                            parser.cursor.peek()?.token,
                            Token::GreaterThan(..)
                                | Token::GreaterThanEqual(..)
                                | Token::LessThan(..)
                                | Token::LessThanEqual(..)
                                | Token::Equal(..)
                                | Token::Plus(..)
                                | Token::Minus(..)
                                | Token::Asterisk(..)
                                | Token::Solidus(..)
                        ) =>
                    {
                        // special case:
                        // `when ((8 + 6) > 13)`
                        // the `(8 + 6)` above is operation, not condition
                        Err(Error { kind: ErrorKind::TryParseError, span: *span })
                    }
                    _ => condition,
                },
                _ => condition,
            }
        })
        .or_else(|_| self.parse_less_condition_atom())
    }

    // Precedence-climbing worker for guards: `or` looser than `and`; a leaf is
    // ( <condition> ) | not <condition-atom> | <condition-atom>.
    fn parse_less_condition_recursively(
        &mut self,
        needs_parens: bool,
        precedence: u8,
    ) -> PResult<LessCondition<'a>> {
        let mut left = if precedence >= PRECEDENCE_AND {
            let peek = self.cursor.peek()?;
            if matches!(peek.token, Token::LParen(..)) {
                let Span { start, .. } = self.cursor.bump()?.span;
                let (condition, end) = self.parse_less_guard_paren_condition(needs_parens)?;
                LessCondition::Parenthesized(LessParenthesizedCondition {
                    condition: self.alloc(condition),
                    span: Span { start, end },
                })
            } else if peek.is_ident_raw(self.source, "not") {
                let Span { start, .. } = self.cursor.bump()?.span;
                let (condition, end) = if self.cursor.eat_l_paren()?.is_some() {
                    self.parse_less_guard_paren_condition(needs_parens)?
                } else {
                    // less.js also accepts a bare operand: `when not @a`
                    let condition = self.parse_less_condition_atom()?;
                    let end = condition.span().end;
                    (condition, end)
                };
                LessCondition::Negated(LessNegatedCondition {
                    condition: self.alloc(condition),
                    span: Span { start, end },
                })
            } else {
                if needs_parens {
                    let TokenWithSpan { token, span } = self.cursor.bump()?;
                    return Err(Error { kind: ErrorKind::Unexpected("(", token.symbol()), span });
                }
                self.parse_less_condition_atom()?
            }
        } else {
            self.parse_less_condition_recursively(needs_parens, precedence + 1)?
        };

        loop {
            let peek = self.cursor.peek()?;
            let op = if peek.is_ident_raw(self.source, "and") && precedence == PRECEDENCE_AND {
                LessBinaryConditionOperator {
                    kind: LessBinaryConditionOperatorKind::And,
                    span: self.cursor.bump()?.span,
                }
            } else if peek.is_ident_raw(self.source, "or") && precedence == PRECEDENCE_OR {
                LessBinaryConditionOperator {
                    kind: LessBinaryConditionOperatorKind::Or,
                    span: self.cursor.bump()?.span,
                }
            } else {
                break;
            };

            // multiple conditions in Less are right-associated
            let right = self.parse_less_condition_recursively(needs_parens, precedence)?;

            let span = Span { start: left.span().start, end: right.span().end };
            left = LessCondition::Binary(LessBinaryCondition {
                left: self.alloc(left),
                op,
                right: self.alloc(right),
                span,
            });
        }

        Ok(left)
    }

    // An identifier interleaving static parts with `@{ <name> }` / `${ <name> }`
    // interpolation. https://lesscss.org/features/#variables-feature-variable-interpolation
    pub(super) fn parse_less_interpolated_ident(&mut self) -> PResult<InterpolableIdent<'a>> {
        debug_assert_eq!(self.syntax, Syntax::Less);

        let (first, Span { start, mut end }) = match self.cursor.peek()? {
            TokenWithSpan { token: Token::Ident(..), .. } => {
                let (ident, ident_span) = self.cursor.expect_ident()?;
                (
                    LessInterpolatedIdentElement::Static(
                        self.interpolable_ident_static_part(ident, ident_span),
                    ),
                    ident_span,
                )
            }
            TokenWithSpan { token: Token::AtLBraceVar(..), .. } => {
                let interpolation = self.parse::<LessVariableInterpolation>()?;
                let span = interpolation.span;
                (LessInterpolatedIdentElement::Variable(interpolation), span)
            }
            TokenWithSpan { token: Token::DollarLBraceVar(..), .. }
                if matches!(
                    self.state.qualified_rule_ctx,
                    Some(QualifiedRuleContext::DeclarationName)
                ) =>
            {
                let interpolation = self.parse::<LessPropertyInterpolation>()?;
                let span = interpolation.span;
                (LessInterpolatedIdentElement::Property(interpolation), span)
            }
            TokenWithSpan { token, span } => {
                return Err(Error {
                    kind: ErrorKind::ExpectOneOf(vec!["<ident>", "@{"], token.symbol()),
                    span: *span,
                });
            }
        };

        let mut elements = self.parse_less_interpolated_ident_rest(&mut end)?;
        if elements.is_empty()
            && let LessInterpolatedIdentElement::Static(ident) = first
        {
            return Ok(InterpolableIdent::Literal(Ident { name: ident.value, span: ident.span }));
        }

        elements.insert(0, first);
        Ok(InterpolableIdent::LessInterpolated(self.alloc(LessInterpolatedIdent {
            elements: elements.into_arena_slice(),
            span: Span { start, end },
        })))
    }

    // The static/`@{…}`/`${…}` element sequence after an interpolated ident's first part.
    pub(super) fn parse_less_interpolated_ident_rest(
        &mut self,
        end: &mut u32,
    ) -> PResult<oxc_allocator::Vec<'a, LessInterpolatedIdentElement<'a>>> {
        let mut elements = self.vec();
        loop {
            if let Some((token, span)) = self.cursor.tokenizer.scan_ident_template()? {
                *end = span.end;
                elements.push(LessInterpolatedIdentElement::Static(
                    self.interpolable_ident_static_part(token, span),
                ));
            } else {
                match self.cursor.peek()? {
                    TokenWithSpan { token: Token::AtLBraceVar(..), span: at_lbrace_var_span }
                        if *end == at_lbrace_var_span.start =>
                    {
                        let variable = self.parse::<LessVariableInterpolation>()?;
                        *end = variable.span.end;
                        elements.push(LessInterpolatedIdentElement::Variable(variable));
                    }
                    TokenWithSpan {
                        token: Token::DollarLBraceVar(..),
                        span: dollar_lbrace_var_span,
                    } if matches!(
                        self.state.qualified_rule_ctx,
                        Some(QualifiedRuleContext::DeclarationName)
                    ) && *end == dollar_lbrace_var_span.start =>
                    {
                        let property = self.parse::<LessPropertyInterpolation>()?;
                        *end = property.span.end;
                        elements.push(LessInterpolatedIdentElement::Property(property));
                    }
                    _ => return Ok(elements),
                }
            }
        }
    }

    // <mixin-call> [ <lookups> ]?   (a mixin call, optionally with `[...]` lookups)
    pub(super) fn parse_less_maybe_mixin_call_or_with_lookups(
        &mut self,
    ) -> PResult<ComponentValue<'a>> {
        let mixin_call = self.parse::<LessMixinCall>()?;
        if matches!(self.cursor.peek()?.token, Token::LBracket(..)) {
            let lookups = self.parse::<LessLookups>()?;
            let span = Span { start: mixin_call.span.start, end: lookups.span.end };
            Ok(ComponentValue::LessNamespaceValue(self.alloc(LessNamespaceValue {
                callee: LessNamespaceValueCallee::LessMixinCall(mixin_call),
                lookups,
                span,
            })))
        } else if mixin_call.args.is_none() {
            // less.js `mixin.call(inValue)`: without parens or lookups it is no call in a value.
            // A variable then keeps it as text (`permissiveValue`): `@v: .a .b` is a selector for `@{v}`
            Err(Error { kind: ErrorKind::UnexpectedLessMixinCall, span: mixin_call.span })
        } else {
            Ok(ComponentValue::LessMixinCall(self.alloc(mixin_call)))
        }
    }

    // <variable> [ '(' ')' | <lookups> ]?   (a variable, a detached-ruleset call,
    // or a variable with `[...]` map lookups)
    pub(super) fn parse_less_maybe_variable_or_with_lookups(
        &mut self,
    ) -> PResult<ComponentValue<'a>> {
        let variable = self.parse::<LessVariable>()?;
        match self.cursor.peek()? {
            // a detached-ruleset call in value position: `a: @a();`
            TokenWithSpan { token: Token::LParen(..), span } if variable.span.end == span.start => {
                self.cursor.bump()?;
                let (_, Span { end, .. }) = self.cursor.expect_r_paren()?;
                let span = Span { start: variable.span.start, end };
                Ok(ComponentValue::LessVariableCall(LessVariableCall { span, variable }))
            }
            TokenWithSpan { token: Token::LBracket(..), span }
                if variable.span.end == span.start =>
            {
                let lookups = self.parse::<LessLookups>()?;
                let span = Span { start: variable.span.start, end: lookups.span.end };
                Ok(ComponentValue::LessNamespaceValue(self.alloc(LessNamespaceValue {
                    callee: LessNamespaceValueCallee::LessVariable(variable),
                    lookups,
                    span,
                })))
            }
            _ => Ok(ComponentValue::LessVariable(variable)),
        }
    }

    // A Less arithmetic operation: <value> [ [ '+' | '-' | '*' | '/' ] <value> ]*
    // ('*' / '/' bind tighter than '+' / '-'). https://lesscss.org/functions/#math
    pub(super) fn parse_less_operation(
        &mut self,
        allow_mixin_call: bool,
    ) -> PResult<ComponentValue<'a>> {
        self.parse_less_operation_recursively(allow_mixin_call, 0)
    }

    /// less.js's `dimension` takes only `[a-z_]+` as the unit (`/^([+-]?\d*\.?\d+)(%|[a-z_]+)?/i`),
    /// so a `-` ends it: `2-round(1.5)` is `2 - round(1.5)` and `1px-2px` is `1px - 2px`,
    /// not a dimension with unit `-round` / `px-2px` as css-syntax-3 lexes it.
    /// Such a token, the one last lexed, is split before the `-`, which is left as the next token.
    ///
    /// NOTE: O(n²) in the length of a glued chain (`1px-2px-3px-...`): each split re-lexes the rest of the token.
    /// Make it linear by ending the unit at `-` in the tokenizer, for Less values only.
    fn less_dimension_operand(
        &mut self,
        dimension: crate::token::Dimension<'a>,
        span: Span,
    ) -> PResult<ComponentValue<'a>> {
        let unit = dimension.unit.raw;
        // Split only where `[a-z_]+` ends at a `-` (in `1px2-3px` it ends at the `2`: kept as is),
        // and not in a custom property value, where lessc does no math
        let split = unit
            .find(|c: char| !c.is_ascii_alphabetic() && c != '_')
            .filter(|&unit_len| unit.as_bytes()[unit_len] == b'-')
            .filter(|_| self.state.less_ctx & LESS_CTX_CUSTOM_PROPERTY == 0);
        let Some(unit_len) = split else {
            return self.dimension(dimension, span).map(ComponentValue::Dimension);
        };
        let minus = span.start + compact_offset(dimension.value.raw.len() + unit_len);
        // With no operand after the `-` (`1px-;`, `1px--`, `1px- * 2`), kept as is: lessc drops the `-`.
        // Look past trivia only after a space, as the operator loop does (`1px-/**/2px` is no subtraction)
        let operand_follows = if is_followed_by_whitespace(self.source, minus + 1) {
            let state = self.cursor.tokenizer.state.clone();
            let comments = self.cursor.tokenizer.comments_count();
            let next = self.cursor.peek()?.span.start;
            let follows = starts_less_operand(self.source, next);
            if follows {
                // The peeked token is lexed again after the rewind below
                self.cursor.tokenizer.state = state;
                self.cursor.tokenizer.truncate_comments(comments);
            }
            follows
        } else {
            starts_less_operand(self.source, minus + 1)
        };
        if !operand_follows {
            return self.dimension(dimension, span).map(ComponentValue::Dimension);
        }
        let span = Span { start: span.start, end: minus };
        let value = if unit_len == 0 {
            Number::try_from((dimension.value, span)).map(ComponentValue::Number)?
        } else {
            let unit = crate::token::Ident { raw: &unit[..unit_len], escaped: false };
            let dimension = crate::token::Dimension { value: dimension.value, unit };
            self.dimension(dimension, span).map(ComponentValue::Dimension)?
        };
        self.cursor.tokenizer.rewind_to(minus + 1);
        self.cursor.cached_token = Some(TokenWithSpan {
            token: Token::Minus(crate::token::Minus {}),
            span: Span { start: minus, end: minus + 1 },
        });
        Ok(value)
    }

    // Precedence-climbing worker for `parse_less_operation`.
    fn parse_less_operation_recursively(
        &mut self,
        allow_mixin_call: bool,
        precedence: u8,
    ) -> PResult<ComponentValue<'a>> {
        let mut left = if precedence >= PRECEDENCE_MULTIPLY {
            match self.cursor.peek()?.token {
                Token::LParen(..) => self
                    .parse_less_parenthesized_operation(allow_mixin_call)
                    .map(ComponentValue::LessParenthesizedOperation)?,
                Token::Minus(..) => {
                    // less.js negates only a glued `@var`, `$prop` or `(`;
                    // otherwise its keyword regex (`[\w-]+`) reads the `-` alone,
                    // as in `a:hover when (2 = true) {5:-}` or `1 -"t"`
                    let end = self.cursor.peek()?.span.end as usize;
                    if matches!(self.source.as_bytes().get(end), Some(b'@' | b'$' | b'(')) {
                        self.parse::<LessNegativeValue>().map(ComponentValue::LessNegativeValue)?
                    } else {
                        let span = self.cursor.bump()?.span;
                        ComponentValue::InterpolableIdent(InterpolableIdent::Literal(Ident {
                            name: "-",
                            span,
                        }))
                    }
                }
                _ => {
                    let value = if let Some((dimension, span)) =
                        self.cursor.eat_token(TokenWithSpan::dimension)?
                    {
                        self.less_dimension_operand(dimension, span)?
                    } else {
                        self.parse_component_value_atom()?
                    };
                    if let ComponentValue::LessMixinCall(mixin_call) = &value
                        && !allow_mixin_call
                    {
                        self.recoverable_errors.push(Error {
                            kind: ErrorKind::UnexpectedLessMixinCall,
                            span: mixin_call.span,
                        });
                    }
                    value
                }
            }
        } else {
            self.parse_less_operation_recursively(allow_mixin_call, precedence + 1)?
        };

        // delimiter can't be calculated (same guard as the SassScript path):
        // `func(20px, +20px)` / `func(20px,-20px)` are two args in lessc,
        // never a `,`-left operation.
        // Nor can the keyword `-`: `1-*2` is an error in lessc
        if matches!(
            left,
            ComponentValue::Delimiter(..)
                | ComponentValue::InterpolableIdent(InterpolableIdent::Literal(Ident {
                    name: "-",
                    ..
                }))
        ) {
            return Ok(left);
        }

        loop {
            let op = match self.cursor.peek()? {
                TokenWithSpan { token: Token::Asterisk(..), .. }
                    if precedence == PRECEDENCE_MULTIPLY =>
                {
                    LessOperationOperator {
                        kind: LessOperationOperatorKind::Multiply,
                        span: self.cursor.bump()?.span,
                    }
                }
                TokenWithSpan { token: Token::Solidus(..), .. }
                    if precedence == PRECEDENCE_MULTIPLY
                        && (self.state.less_ctx & LESS_CTX_ALLOW_DIV != 0
                            || can_be_division_operand(&left)) =>
                {
                    LessOperationOperator {
                        kind: LessOperationOperatorKind::Division,
                        span: self.cursor.bump()?.span,
                    }
                }
                TokenWithSpan { token: Token::Dot(..), .. }
                    if precedence == PRECEDENCE_MULTIPLY =>
                {
                    // `./`: the explicit division of `math=parens-division`
                    let Span { start, .. } = self.cursor.bump()?.span;
                    let (_, Span { end, .. }) =
                        self.cursor.expect_solidus_without_ws_or_comments()?;
                    LessOperationOperator {
                        kind: LessOperationOperatorKind::DotDivision,
                        span: Span { start, end },
                    }
                }
                // A `+`/`-` is a binary operator when followed by whitespace
                // or glued to the left operand, as less.js `addition` reads it
                // (`/^[-+]\s+/ || !isSpaced && ...`): `@a - @b` and `1-(1)`
                // are subtractions, but `@a -@b` is two values (`-@b` is a
                // signed value, not an operator), see the `margin` shorthand.
                // NOTE: Neither side is checked to be a less.js `operand`, spaced or glued alike:
                // lessc rejects `foo + 1` / `foo+(1)` and reads `1 + "t"` / `1+foo` as two values (the sign dropped).
                // Matching it needs one operand check for every operator path here, named colors included.
                TokenWithSpan { token: token @ (Token::Plus(..) | Token::Minus(..)), span }
                    if precedence == PRECEDENCE_PLUS
                        && (is_followed_by_whitespace(self.source, span.end)
                            || (!util::is_spaced_before(self.source, span.start)
                                && self.state.less_ctx & LESS_CTX_CUSTOM_PROPERTY == 0
                                && starts_less_operand(self.source, span.end))
                            || self.state.less_ctx & LESS_CTX_ALLOW_DIV != 0) =>
                {
                    LessOperationOperator {
                        kind: if matches!(token, Token::Plus(..)) {
                            LessOperationOperatorKind::Plus
                        } else {
                            LessOperationOperatorKind::Minus
                        },
                        span: self.cursor.bump()?.span,
                    }
                }
                // A sign the lexer folded into a number/dimension token is a
                // binary operator only when glued to the left operand, for `+` and `-` alike:
                // lessc reads `10px+20px` as `30px` but `10px +20px` as the two-value list `10px 20px`.
                token @ TokenWithSpan { token: Token::Number(..), span }
                    if precedence == PRECEDENCE_PLUS
                        && token
                            .number_raw(self.source)
                            .is_some_and(|raw| raw.starts_with('+') || raw.starts_with('-'))
                        && !util::is_spaced_before(self.source, span.start) =>
                {
                    let (number, number_span) = self.cursor.expect_number()?;
                    let op = LessOperationOperator {
                        kind: if number.raw.starts_with('+') {
                            LessOperationOperatorKind::Plus
                        } else {
                            LessOperationOperatorKind::Minus
                        },
                        span: Span { start: number_span.start, end: number_span.start + 1 },
                    };
                    let span = Span { start: left.span().start, end: number_span.end };
                    let right = {
                        let span = Span { start: number_span.start + 1, end: number_span.end };
                        let raw = &number.raw[1..];
                        raw.parse()
                            .map_err(|_| Error { kind: ErrorKind::InvalidNumber, span })
                            .map(|value| ComponentValue::Number(Number { span, value }))?
                    };
                    left = ComponentValue::LessBinaryOperation(LessBinaryOperation {
                        left: self.alloc(left),
                        op,
                        right: self.alloc(right),
                        span,
                    });
                    continue;
                }
                token @ TokenWithSpan { token: Token::Dimension(..), span }
                    if precedence == PRECEDENCE_PLUS
                        && token
                            .dimension_value_raw(self.source)
                            .is_some_and(|raw| raw.starts_with('+') || raw.starts_with('-'))
                        && !util::is_spaced_before(self.source, span.start) =>
                {
                    let (dimension, dimension_span) = self.cursor.expect_dimension()?;
                    let op = LessOperationOperator {
                        kind: if dimension.value.raw.starts_with('+') {
                            LessOperationOperatorKind::Plus
                        } else {
                            LessOperationOperatorKind::Minus
                        },
                        span: Span { start: dimension_span.start, end: dimension_span.start + 1 },
                    };
                    let mut right = self.less_dimension_operand(
                        crate::token::Dimension {
                            value: crate::token::Number { raw: &dimension.value.raw[1..] },
                            unit: dimension.unit,
                        },
                        Span { start: dimension_span.start + 1, end: dimension_span.end },
                    )?;
                    // multiplication binds tighter than the split-off sign:
                    // `(6px-1px*2)` is `6px - (1px * 2)`
                    while matches!(
                        &self.cursor.peek()?.token,
                        Token::Asterisk(..) | Token::Solidus(..)
                    ) {
                        let mul_op = LessOperationOperator {
                            kind: if matches!(&self.cursor.peek()?.token, Token::Asterisk(..)) {
                                LessOperationOperatorKind::Multiply
                            } else {
                                LessOperationOperatorKind::Division
                            },
                            span: self.cursor.bump()?.span,
                        };
                        let mul_rhs = self.parse_less_operation_recursively(
                            allow_mixin_call,
                            PRECEDENCE_MULTIPLY + 1,
                        )?;
                        let span = Span { start: right.span().start, end: mul_rhs.span().end };
                        right = ComponentValue::LessBinaryOperation(LessBinaryOperation {
                            left: self.alloc(right),
                            op: mul_op,
                            right: self.alloc(mul_rhs),
                            span,
                        });
                    }
                    let span = Span { start: left.span().start, end: right.span().end };
                    left = ComponentValue::LessBinaryOperation(LessBinaryOperation {
                        left: self.alloc(left),
                        op,
                        right: self.alloc(right),
                        span,
                    });
                    continue;
                }
                _ => break,
            };

            let right = self.parse_less_operation_recursively(allow_mixin_call, precedence + 1)?;
            let span = Span { start: left.span().start, end: right.span().end };
            left = ComponentValue::LessBinaryOperation(LessBinaryOperation {
                left: self.alloc(left),
                op,
                right: self.alloc(right),
                span,
            });
        }

        Ok(left)
    }

    // ( <operation> )   (parentheses force math mode on their contents)
    fn parse_less_parenthesized_operation(
        &mut self,
        allow_mixin_call: bool,
    ) -> PResult<LessParenthesizedOperation<'a>> {
        let (_, Span { start, .. }) = self.cursor.expect_l_paren()?;
        let operation = self
            .with_state(ParserState {
                less_ctx: self.state.less_ctx | LESS_CTX_ALLOW_DIV,
                ..self.state.clone()
            })
            .parse_less_operation(allow_mixin_call)?;
        let (_, Span { end, .. }) = self.cursor.expect_r_paren()?;
        Ok(LessParenthesizedOperation {
            operation: self.alloc(operation),
            span: Span { start, end },
        })
    }

    // A style rule that may carry a guard: <selector-list> [ when <guard> ]? { <block> }
    // (guards are only allowed on a single-selector rule).
    pub(super) fn parse_less_qualified_rule(&mut self) -> PResult<Statement<'a>> {
        debug_assert_eq!(self.syntax, Syntax::Less);

        let selector_list = self
            .with_state(ParserState {
                qualified_rule_ctx: Some(QualifiedRuleContext::Selector),
                ..self.state
            })
            .parse::<SelectorList>()?;

        if self.cursor.peek()?.is_ident_raw(self.source, "when") {
            // less.js: "Guards are only currently allowed on a single
            // selector." — a guard on a selector list is rejected whether
            // the comma comes before or after the `when`.
            if selector_list.selectors.len() > 1 {
                let span = self.cursor.peek()?.span;
                return Err(Error { kind: ErrorKind::LessGuardOnMultipleComplexSelectors, span });
            }
            let guard = self.parse::<LessConditions>()?;
            let block = self.parse::<SimpleBlock>()?;
            let span = Span { start: selector_list.span.start, end: block.span.end };
            return Ok(Statement::LessConditionalQualifiedRule(self.alloc(
                LessConditionalQualifiedRule { selector: selector_list, guard, block, span },
            )));
        }

        let block = self.parse::<SimpleBlock>()?;
        let span = Span { start: selector_list.span.start, end: block.span.end };
        Ok(Statement::QualifiedRule(QualifiedRule { selector: selector_list, block, span }))
    }

    // A `#…`-led value that is either a <hex-color> or an id-selector <mixin-call>.
    pub(super) fn parse_maybe_hex_color_or_less_mixin_call(
        &mut self,
    ) -> PResult<ComponentValue<'a>> {
        debug_assert_eq!(self.syntax, Syntax::Less);

        let attempt = self.try_parse(|parser| {
            let hex_color = parser.parse::<HexColor>()?;
            match parser.cursor.peek()? {
                // `#ns()` / `#ns[key]`, the lookup also apart from its namespace
                // (`#ns [key]`: less.js skips that whitespace)
                TokenWithSpan { token: Token::LParen(..) | Token::LBracket(..), span } => {
                    Err(Error { kind: ErrorKind::TryParseError, span: *span })
                }
                TokenWithSpan { token: Token::Dot(..) | Token::Hash(..), span }
                    if hex_color.span.end == span.start =>
                {
                    Err(Error { kind: ErrorKind::TryParseError, span: *span })
                }
                _ => Ok(hex_color),
            }
        });
        match attempt {
            Err(Error { kind: ErrorKind::TryParseError, .. }) => {
                self.parse_less_maybe_mixin_call_or_with_lookups()
            }
            hex_color => hex_color.map(ComponentValue::HexColor),
        }
    }

    // A Less list: space- or comma-separated values (comma binds looser than space).
    pub(super) fn parse_maybe_less_list(
        &mut self,
        allow_comma: bool,
    ) -> PResult<ComponentValue<'a>> {
        use util::ListSeparatorKind;

        let single_value = if allow_comma {
            self.parse_maybe_less_list(false)?
        } else if let Token::Exclamation(..) = self.cursor.peek()?.token {
            self.parse().map(ComponentValue::ImportantAnnotation)?
        } else {
            self.parse_less_operation(/* allow_mixin_call */ true)?
        };

        let mut elements = self.vec();
        let mut comma_spans: Option<oxc_allocator::Vec<'a, Span>> = None;
        let mut separator = ListSeparatorKind::Unknown;
        let mut end = single_value.span().end;
        loop {
            match self.cursor.peek()?.token {
                Token::LBrace(..)
                | Token::RBrace(..)
                | Token::RParen(..)
                | Token::Semicolon(..)
                | Token::Colon(..)
                | Token::DotDotDot(..)
                | Token::Eof(..) => break,
                Token::Comma(..) => {
                    if !allow_comma {
                        break;
                    }
                    if separator == ListSeparatorKind::Space {
                        break;
                    }
                    if separator == ListSeparatorKind::Unknown {
                        separator = ListSeparatorKind::Comma;
                    }
                    let TokenWithSpan { span, .. } = self.cursor.bump()?;
                    end = span.end;
                    if let Some(spans) = &mut comma_spans {
                        spans.push(span);
                    } else {
                        comma_spans = Some(self.vec1(span));
                    }
                }
                Token::Exclamation(..) => {
                    if let Ok(important_annotation) = self.try_parse(ImportantAnnotation::parse) {
                        if end < important_annotation.span.start
                            && separator == ListSeparatorKind::Unknown
                        {
                            separator = ListSeparatorKind::Space;
                        }
                        end = important_annotation.span.end;
                        elements.push(ComponentValue::ImportantAnnotation(important_annotation));
                    } else {
                        break;
                    }
                }
                _ => {
                    if separator == ListSeparatorKind::Unknown {
                        separator = ListSeparatorKind::Space;
                    }
                    let item = if separator == ListSeparatorKind::Comma {
                        self.parse_maybe_less_list(false)?
                    } else {
                        self.parse_less_operation(/* allow_mixin_call */ true)?
                    };
                    end = item.span().end;
                    elements.push(item);
                }
            }
        }

        if elements.is_empty() && separator != ListSeparatorKind::Comma {
            // If there is a trailing comma it can be a list,
            // though there is only one element.
            Ok(single_value)
        } else {
            debug_assert_ne!(separator, ListSeparatorKind::Unknown);

            let span = Span { start: single_value.span().start, end };
            elements.insert(0, single_value);
            Ok(ComponentValue::LessList(LessList {
                span,
                elements: elements.into_arena_slice(),
                comma_spans: comma_spans.map(oxc_allocator::Vec::into_arena_slice),
            }))
        }
    }
}

// https://lesscss.org/features/#mixin-guards-feature
//
// A guard: when <condition> [ , <condition> ]*
impl<'a> Parse<'a> for LessConditions<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let token = input.cursor.bump()?;
        let when_span = if token.is_ident_raw(input.source, "when") {
            token.span
        } else {
            return Err(Error { kind: ErrorKind::ExpectLessKeyword("when"), span: token.span });
        };

        let first = input.parse_less_condition(true)?;
        let mut span = first.span();

        let mut conditions = input.vec1(first);
        let mut comma_spans = input.vec();
        // A comma may also separate the next guarded selector of the rule
        // (`.a when (..), .b when (..) {`), so only consume it when a
        // condition actually follows.
        while matches!(input.cursor.peek()?.token, Token::Comma(..)) {
            let Ok((comma_span, condition)) = input.try_parse(|p| {
                let (_, comma_span) = p.cursor.expect_comma()?;
                let condition = p.parse_less_condition(true)?;
                Ok((comma_span, condition))
            }) else {
                break;
            };
            comma_spans.push(comma_span);
            conditions.push(condition);
        }
        debug_assert_eq!(comma_spans.len() + 1, conditions.len());

        if let Some(last) = conditions.last() {
            span.end = last.span().end;
        }
        Ok(LessConditions {
            span,
            conditions: conditions.into_arena_slice(),
            when_span,
            comma_spans: comma_spans.into_arena_slice(),
        })
    }
}

// https://lesscss.org/features/#detached-rulesets-feature
//
// A detached ruleset (a `{ <block> }` stored in a variable).
impl<'a> Parse<'a> for LessDetachedRuleset<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let block = input.parse::<SimpleBlock>()?;
        let span = block.span;
        Ok(LessDetachedRuleset { span, block })
    }
}

// https://lesscss.org/functions/#string-functions-e
//
// An escaped string: '~' <string>   (e.g. `~"raw value"`)
impl<'a> Parse<'a> for LessEscapedStr<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, Span { start, .. }) = input.cursor.expect_tilde()?;
        // less.js skips whitespace and comments after the `~`, so `~ "x"` is the same as `~"x"`.
        input.cursor.tokenizer.skip_ws_or_comment();
        let str = {
            let (str, span) = input.cursor.tokenizer.scan_string_only()?;
            input.str(str, span)
        };
        let span = Span { start, end: str.span().end };
        Ok(LessEscapedStr { span, str })
    }
}

// https://lesscss.org/features/#extend-feature
//
// One extend target inside `:extend(...)`: <complex-selector> [ all ]?
impl<'a> Parse<'a> for LessExtend<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let mut selector = input.parse::<ComplexSelector>()?;

        let span = selector.span;
        let mut all = None;

        if let [
            ..,
            complex_child,
            ComplexSelectorChild::Combinator(Combinator {
                kind: CombinatorKind::Descendant, ..
            }),
            ComplexSelectorChild::CompoundSelector(CompoundSelector { children, .. }),
        ] = selector.children
            && let [
                SimpleSelector::Type(TypeSelector::TagName(TagNameSelector {
                    name: WqName { name: InterpolableIdent::Literal(token_all), prefix: None, .. },
                    ..
                })),
            ] = children
            && token_all.span.slice(input.source) == "all"
        {
            all = Some(Ident { name: token_all.name, span: token_all.span });
            selector.span.end = complex_child.span().end;
            selector.children = &selector.children[..selector.children.len() - 2];
        }

        Ok(LessExtend { span, selector, all })
    }
}

// <less-extend> [ , <less-extend> ]*   (the contents of `:extend(...)`)
impl<'a> Parse<'a> for LessExtendList<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let first = input.parse::<LessExtend>()?;
        let mut span = first.span;

        let mut elements = input.vec1(first);
        let mut comma_spans = input.vec();
        while let Some((_, comma_span)) = input.cursor.eat_comma()? {
            comma_spans.push(comma_span);
            elements.push(input.parse()?);
        }
        debug_assert_eq!(comma_spans.len() + 1, elements.len());

        if let Some(last) = elements.last() {
            span.end = last.span.end;
        }
        Ok(LessExtendList {
            span,
            elements: elements.into_arena_slice(),
            comma_spans: comma_spans.into_arena_slice(),
        })
    }
}

// The selector-attached extend form: '&' :extend( <extend-list> )
impl<'a> Parse<'a> for LessExtendRule<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let nesting_selector = input.parse::<NestingSelector>()?;
        if nesting_selector.suffix.is_some() {
            return Err(Error {
                kind: ErrorKind::ExpectLessExtendRule,
                span: nesting_selector.span,
            });
        }

        let pseudo_class_selector = input.parse::<PseudoClassSelector>()?;
        util::assert_no_ws_or_comment(nesting_selector.span, pseudo_class_selector.span)?;
        let span = Span { start: nesting_selector.span.start, end: pseudo_class_selector.span.end };

        let name_of_extend = match pseudo_class_selector.name {
            InterpolableIdent::Literal(ident) if ident.span.slice(input.source) == "extend" => {
                ident
            }
            _ => return Err(Error { kind: ErrorKind::ExpectLessExtendRule, span }),
        };
        let Some(PseudoClassSelectorArg {
            kind: PseudoClassSelectorArgKind::LessExtendList(extend),
            ..
        }) = pseudo_class_selector.arg
        else {
            return Err(Error { kind: ErrorKind::ExpectLessExtendRule, span });
        };

        Ok(LessExtendRule { span, nesting_selector, name_of_extend, extend })
    }
}

// The Less `%(…)` string-format function name.
// https://lesscss.org/functions/#string-functions-format
impl<'a> Parse<'a> for LessFormatFunction {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, span) = input.cursor.expect_percent()?;
        Ok(LessFormatFunction { span })
    }
}

// https://lesscss.org/features/#import-atrules-feature-import-options
//
// ( [ less | css | multiple | once | inline | reference | optional ]# )
impl<'a> Parse<'a> for LessImportOptions<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, Span { start, .. }) = input.cursor.expect_l_paren()?;

        let mut names = input.vec_with_capacity(1);
        let mut comma_spans = input.vec();
        while input.cursor.peek()?.ident_raw(input.source).is_some_and(|raw| {
            matches!(
                raw,
                "less" | "css" | "multiple" | "once" | "inline" | "reference" | "optional"
            )
        }) {
            names.push(input.parse()?);
            if !matches!(input.cursor.peek()?.token, Token::RParen(..)) {
                comma_spans.push(input.cursor.expect_comma()?.1);
            }
        }
        debug_assert!(names.len() - comma_spans.len() <= 1);

        let (_, Span { end, .. }) = input.cursor.expect_r_paren()?;

        Ok(LessImportOptions {
            names: names.into_arena_slice(),
            comma_spans: comma_spans.into_arena_slice(),
            span: Span { start, end },
        })
    }
}

// @import ( <import-options> ) [ <string> | <url> ] <media-query-list>?
impl<'a> Parse<'a> for LessImportPrelude<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let options = input.parse::<LessImportOptions>()?;
        let start = options.span.start;

        let href = match &input.cursor.peek()?.token {
            Token::Str(..) | Token::StrTemplate(..) => input.parse().map(ImportPreludeHref::Str)?,
            _ => input.parse().map(ImportPreludeHref::Url)?,
        };
        let mut end = href.span().end;

        let media = if matches!(input.cursor.peek()?.token, Token::Semicolon(..)) {
            None
        } else {
            let media = input.parse::<MediaQueryList>()?;
            end = media.span.end;
            Some(media)
        };

        Ok(LessImportPrelude { href, options, media, span: Span { start, end } })
    }
}

// A quoted string containing `@{ <name> }` / `${ <name> }` interpolation.
// https://lesscss.org/features/#variables-feature-variable-interpolation
impl<'a> Parse<'a> for LessInterpolatedStr<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (first, first_span) = input.cursor.expect_str_template()?;
        let quote = first.raw.bytes().next().unwrap();
        debug_assert!(quote == b'\'' || quote == b'"');
        let mut span = first_span;
        let mut elements = input.vec1(LessInterpolatedStrElement::Static(
            input.interpolable_str_static_part(first, first_span),
        ));

        let mut is_parsing_static_part = false;
        loop {
            if is_parsing_static_part {
                let (token, str_tpl_span) = input.cursor.tokenizer.scan_string_template(quote)?;
                let tail = token.tail;
                let end = str_tpl_span.end;
                elements.push(LessInterpolatedStrElement::Static(
                    input.interpolable_str_static_part(token, str_tpl_span),
                ));
                if tail {
                    span.end = end;
                    break;
                }
            } else {
                // '@' or '$' is consumed, so '{' left only
                let start = input.cursor.expect_l_brace()?.1.start - 1;
                let (name, name_span) =
                    input.cursor.expect_name_without_ws_or_comments(/* less_name */ true)?;

                let end = input.cursor.expect_r_brace()?.1.end;
                elements.push(match input.source.as_bytes().get(start as usize) {
                    Some(b'@') => LessInterpolatedStrElement::Variable(LessVariableInterpolation {
                        name: input.ident(name, name_span),
                        span: Span { start, end },
                    }),
                    Some(b'$') => LessInterpolatedStrElement::Property(LessPropertyInterpolation {
                        name: input.ident(name, name_span),
                        span: Span { start, end },
                    }),
                    _ => unreachable!(),
                });
            }
            is_parsing_static_part = !is_parsing_static_part;
        }

        Ok(LessInterpolatedStr { span, elements: elements.into_arena_slice() })
    }
}

// Inline JavaScript evaluation: '~'? '`' <code> '`'  (deprecated Less feature)
impl<'a> Parse<'a> for LessJavaScriptSnippet<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let tilde = input.cursor.eat_tilde()?;
        let (token, span) = input.cursor.expect_backtick_code()?;

        Ok(LessJavaScriptSnippet {
            code: &token.raw[1..token.raw.len() - 1],
            raw: token.raw,
            escaped: tilde.is_some(),
            span: Span { start: tilde.map_or(span.start, |(_, span)| span.start), end: span.end },
        })
    }
}

// The Less `~` function-name marker.
impl<'a> Parse<'a> for LessListFunction {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, span) = input.cursor.expect_tilde()?;
        Ok(LessListFunction { span })
    }
}

// https://lesscss.org/features/#maps-feature
//
// A map lookup: '[' <lookup-name>? ']'
impl<'a> Parse<'a> for LessLookup<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let (_, Span { start, .. }) = input.cursor.expect_l_bracket()?;
        let name = if let Token::RBracket(..) = input.cursor.peek()?.token {
            None
        } else {
            Some(input.parse()?)
        };
        let (_, Span { end, .. }) = input.cursor.expect_r_bracket()?;
        Ok(LessLookup { name, span: Span { start, end } })
    }
}

// <lookup-name> = @<var> | @@<var> | $<prop> | $@<var> | <ident>
impl<'a> Parse<'a> for LessLookupName<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let is_dollar = {
            let TokenWithSpan { token, span } = input.cursor.peek()?;
            matches!(token, Token::Unknown(..))
                && input.source.as_bytes().get(span.start as usize) == Some(&b'$')
        };
        match input.cursor.peek()?.token {
            Token::AtKeyword(..) => input.parse().map(LessLookupName::LessVariable),
            Token::At(..) => input.parse().map(LessLookupName::LessVariableVariable),
            Token::DollarVar(..) => input.parse().map(LessLookupName::LessPropertyVariable),
            // `[$@var]` — a property lookup whose name is interpolated from a
            // variable; the lone `$` arrives as an <unknown-token>
            Token::Unknown(..) if is_dollar => {
                let dollar_span = input.cursor.bump()?.span;
                let variable = input.parse::<LessVariable>()?;
                util::assert_no_ws_or_comment(dollar_span, variable.span)?;
                let span = Span { start: dollar_span.start, end: variable.span.end };
                Ok(LessLookupName::LessPropertyInterpolation(LessPropertyInterpolation {
                    name: variable.name,
                    span,
                }))
            }
            _ => input.parse().map(LessLookupName::Ident),
        }
    }
}

// <lookup>+   (a chain of `[...]` map lookups)
impl<'a> Parse<'a> for LessLookups<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let first = input.parse::<LessLookup>()?;
        let mut span = first.span;

        let mut lookups = input.vec1(first);
        while let Token::LBracket(..) = input.cursor.peek()?.token {
            lookups.push(input.parse()?);
        }

        if let Some(last) = lookups.last() {
            span.end = last.span.end;
        }
        Ok(LessLookups { span, lookups: lookups.into_arena_slice() })
    }
}

// https://lesscss.org/features/#mixins-feature
//
// <mixin-callee> [ ( <mixin-args> ) ]? [ !important ]?
impl<'a> Parse<'a> for LessMixinCall<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let callee = input.parse::<LessMixinCallee>()?;

        let mut end = callee.span.end;
        let args = if let Some((_, lparen_span)) = input.cursor.eat_l_paren()? {
            let mut semicolon_comes_at = 0;
            let mut args = input.vec();
            let mut comma_spans = input.vec();
            let mut semicolon_spans = input.vec();
            loop {
                match input.cursor.peek()?.token {
                    Token::RParen(..) => {
                        let TokenWithSpan { span, .. } = input.cursor.bump()?;
                        if semicolon_comes_at > 0 {
                            let comma_spans = mem::replace(&mut comma_spans, input.vec());
                            wrap_less_mixin_args_into_less_list(
                                input.allocator,
                                &mut args,
                                comma_spans,
                                semicolon_comes_at,
                            )
                            .map_err(|kind| Error {
                                kind,
                                span: Span {
                                    // We've checked `semicolon_comes_at` must be greater than 0,
                                    // so `args` won't be empty.
                                    start: args.first().unwrap().span().start,
                                    end: args.last().unwrap().span().end,
                                },
                            })?;
                        }
                        end = span.end;
                        break;
                    }
                    Token::LBrace(..) => args.push(LessMixinArgument::Value(
                        ComponentValue::LessDetachedRuleset(input.parse()?),
                    )),
                    Token::Comma(..) => {
                        return Err(Error {
                            kind: ErrorKind::ExpectComponentValue,
                            span: input.cursor.bump()?.span,
                        });
                    }
                    _ => 'maybe: {
                        let value = input.parse_maybe_less_list(/* allow_comma */ false)?;
                        let name = {
                            match value {
                                ComponentValue::LessVariable(variable) => {
                                    LessMixinParameterName::Variable(variable)
                                }
                                ComponentValue::LessPropertyVariable(property) => {
                                    LessMixinParameterName::PropertyVariable(property)
                                }
                                value => {
                                    args.push(LessMixinArgument::Value(value));
                                    break 'maybe;
                                }
                            }
                        };
                        if let Some((_, colon_span)) = input.cursor.eat_colon()? {
                            let value = if matches!(input.cursor.peek()?.token, Token::LBrace(..)) {
                                input.parse().map(ComponentValue::LessDetachedRuleset)?
                            } else {
                                input.parse_maybe_less_list(
                                    /* allow_comma */ semicolon_comes_at > 0,
                                )?
                            };
                            let span = Span { start: name.span().start, end: value.span().end };
                            args.push(LessMixinArgument::Named(LessMixinNamedArgument {
                                span,
                                name,
                                colon_span,
                                value,
                            }));
                        } else if let Some((_, dotdotdot_span)) = input.cursor.eat_dot_dot_dot()? {
                            // unlike definitions, call-site spreads may appear
                            // anywhere and repeat: `.m(@x..., @a: 0)`,
                            // `.aa(@y, @x..., and again, @y...)`
                            let span = Span { start: name.span().start, end: dotdotdot_span.end };
                            args.push(LessMixinArgument::Variadic(LessMixinVariadicArgument {
                                span,
                                name,
                            }));
                        } else {
                            args.push(LessMixinArgument::Value(match name {
                                LessMixinParameterName::Variable(variable) => {
                                    ComponentValue::LessVariable(variable)
                                }
                                LessMixinParameterName::PropertyVariable(property_variable) => {
                                    ComponentValue::LessPropertyVariable(property_variable)
                                }
                            }));
                        }
                    }
                }

                match input.cursor.peek()?.token {
                    Token::RParen(..) => {}
                    Token::Comma(..) => {
                        comma_spans.push(input.cursor.bump()?.span);
                    }
                    Token::Semicolon(..) => {
                        let TokenWithSpan { span, .. } = input.cursor.bump()?;
                        let comma_spans = mem::replace(&mut comma_spans, input.vec());
                        wrap_less_mixin_args_into_less_list(
                            input.allocator,
                            &mut args,
                            comma_spans,
                            semicolon_comes_at,
                        )
                        .map_err(|kind| Error { kind, span })?;
                        semicolon_comes_at = args.len();
                        semicolon_spans.push(span);
                    }
                    _ => {
                        let TokenWithSpan { token, span } = input.cursor.bump()?;

                        return Err(Error {
                            kind: ErrorKind::Unexpected(")", token.symbol()),
                            span,
                        });
                    }
                }
            }
            let is_comma_separated = semicolon_spans.is_empty();
            let separator_spans =
                if semicolon_spans.is_empty() { comma_spans } else { semicolon_spans };
            debug_assert!(args.len() - separator_spans.len() <= 1);
            Some(LessMixinArguments {
                args: args.into_arena_slice(),
                is_comma_separated,
                separator_spans: separator_spans.into_arena_slice(),
                span: Span { start: lparen_span.start, end },
            })
        } else {
            None
        };

        let important = if !matches!(
            input.state.qualified_rule_ctx,
            Some(QualifiedRuleContext::DeclarationValue)
        ) && matches!(input.cursor.peek()?.token, Token::Exclamation(..))
        {
            input.parse::<ImportantAnnotation>().map(Some)?
        } else {
            None
        };

        let span = Span {
            start: callee.span.start,
            end: important.as_ref().map_or(end, |important| important.span.end),
        };
        Ok(LessMixinCall { span, callee, args, important })
    }
}

impl<'a> Parser<'a> {
    // Declared mixin parameters: ( <parameter> [ [ ',' | ';' ] <parameter> ]* )
    // <parameter> = <variable> [ ':' <default> ]? | <value> | <variable>... | ...
    fn parse_less_mixin_parameters(&mut self) -> PResult<LessMixinParameters<'a>> {
        let (_, lparen_span) = self.cursor.expect_l_paren()?;
        let rparen_span;
        let mut semicolon_comes_at = 0;
        let mut params = self.vec();
        let mut comma_spans = self.vec();
        let mut semicolon_spans = self.vec();
        'params: loop {
            match self.cursor.peek()?.token {
                Token::RParen(..) => {
                    rparen_span = self.cursor.bump()?.span;
                    break;
                }
                Token::DotDotDot(..) => {
                    let TokenWithSpan { span, .. } = self.cursor.bump()?;
                    params.push(LessMixinParameter::Variadic(LessMixinVariadicParameter {
                        name: None,
                        span,
                    }));
                    self.cursor.eat_semicolon()?;
                    (_, rparen_span) = self.cursor.expect_r_paren()?;
                    break;
                }
                Token::Comma(..) => {
                    return Err(Error {
                        kind: ErrorKind::ExpectComponentValue,
                        span: self.cursor.bump()?.span,
                    });
                }
                _ => 'maybe: {
                    let value = self
                        .with_state(ParserState {
                            less_ctx: self.state.less_ctx | LESS_CTX_ALLOW_DIV,
                            ..self.state.clone()
                        })
                        .parse::<ComponentValue>()?;
                    let name = {
                        match value {
                            ComponentValue::LessVariable(variable) => {
                                LessMixinParameterName::Variable(variable)
                            }
                            ComponentValue::LessPropertyVariable(property) => {
                                LessMixinParameterName::PropertyVariable(property)
                            }
                            value => {
                                let span = value.span();
                                params.push(LessMixinParameter::Unnamed(
                                    LessMixinUnnamedParameter { span, value },
                                ));
                                break 'maybe;
                            }
                        }
                    };
                    let name_span = name.span();
                    if let Some((_, colon_span)) = self.cursor.eat_colon()? {
                        let value = if matches!(self.cursor.peek()?.token, Token::LBrace(..)) {
                            self.parse().map(ComponentValue::LessDetachedRuleset)?
                        } else {
                            self.with_state(ParserState {
                                less_ctx: self.state.less_ctx | LESS_CTX_ALLOW_DIV,
                                ..self.state.clone()
                            })
                            .parse_maybe_less_list(/* allow_comma */ false)?
                        };
                        let end = value.span().end;
                        let default_value = {
                            let span = Span { start: colon_span.start, end };
                            LessMixinNamedParameterDefaultValue { span, colon_span, value }
                        };
                        let span = Span { start: name_span.start, end };
                        params.push(LessMixinParameter::Named(LessMixinNamedParameter {
                            name,
                            value: Some(default_value),
                            span,
                        }));
                    } else if let Some((_, Span { end, .. })) = self.cursor.eat_dot_dot_dot()? {
                        let span = Span { start: name_span.start, end };
                        params.push(LessMixinParameter::Variadic(LessMixinVariadicParameter {
                            name: Some(name),
                            span,
                        }));
                        if let Some((_, semicolon_span)) = self.cursor.eat_semicolon()? {
                            semicolon_spans.push(semicolon_span);
                        }
                        (_, rparen_span) = self.cursor.expect_r_paren()?;
                        break 'params;
                    } else {
                        params.push(LessMixinParameter::Named(LessMixinNamedParameter {
                            name,
                            value: None,
                            span: name_span,
                        }));
                    }
                }
            }

            match &self.cursor.peek()?.token {
                Token::RParen(..) => {
                    let span = self.cursor.bump()?.span;
                    if semicolon_comes_at > 0 {
                        let comma_spans = mem::replace(&mut comma_spans, self.vec());
                        wrap_less_mixin_params_into_less_list(
                            self.allocator,
                            &mut params,
                            comma_spans,
                            semicolon_comes_at,
                        )
                        .map_err(|kind| Error {
                            kind,
                            span: Span {
                                // We've checked `semicolon_comes_at` must be greater than 0,
                                // so `params` won't be empty.
                                start: params.first().unwrap().span().start,
                                end: params.last().unwrap().span().end,
                            },
                        })?;
                    }
                    rparen_span = span;
                    break;
                }
                Token::Comma(..) => {
                    comma_spans.push(self.cursor.bump()?.span);
                }
                Token::Semicolon(..) => {
                    let span = self.cursor.bump()?.span;
                    let comma_spans = mem::replace(&mut comma_spans, self.vec());
                    wrap_less_mixin_params_into_less_list(
                        self.allocator,
                        &mut params,
                        comma_spans,
                        semicolon_comes_at,
                    )
                    .map_err(|kind| Error { kind, span })?;
                    semicolon_comes_at = params.len();
                    semicolon_spans.push(span);
                }
                // less.js also accepts space-separated parameters
                // (`.m(@a @b)`); each element becomes its own parameter
                _ => {}
            }
        }
        let is_comma_separated = semicolon_spans.is_empty();
        let separator_spans =
            if semicolon_spans.is_empty() { comma_spans } else { semicolon_spans };
        debug_assert!(separator_spans.len() <= params.len());
        Ok(LessMixinParameters {
            params: params.into_arena_slice(),
            is_comma_separated,
            separator_spans: separator_spans.into_arena_slice(),
            span: Span { start: lparen_span.start, end: rparen_span.end },
        })
    }

    /// `.(@v; @i) { ... }` / `#(@v, @k, @i) { ... }` — an anonymous mixin,
    /// used as a callback argument to `each()` and friends.
    pub(super) fn parse_less_anonymous_mixin(&mut self) -> PResult<LessAnonymousMixin<'a>> {
        debug_assert_eq!(self.syntax, Syntax::Less);

        let TokenWithSpan { token, span: head_span } = self.cursor.bump()?;
        if !matches!(token, Token::Dot(..) | Token::NumberSign(..))
            || self.cursor.peek()?.span.start != head_span.end
        {
            return Err(Error { kind: ErrorKind::TryParseError, span: head_span });
        }
        let params = self.parse_less_mixin_parameters()?;
        let block = self.parse::<SimpleBlock>()?;
        let span = Span { start: head_span.start, end: block.span.end };
        Ok(LessAnonymousMixin { span, params, block })
    }
}

// A (possibly namespaced) mixin path: <mixin-name> [ '>' <mixin-name> ]*
impl<'a> Parse<'a> for LessMixinCallee<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let first_name = input.parse::<LessMixinName>()?;
        let mut span = first_name.span();

        let mut children =
            input.vec1(LessMixinCalleeChild { name: first_name, combinator: None, span });
        loop {
            let combinator = input
                .cursor
                .eat_greater_than()?
                .map(|(_, span)| Combinator { kind: CombinatorKind::Child, span });
            let at_name = {
                let TokenWithSpan { token, span } = input.cursor.peek()?;
                matches!(token, Token::Dot(..) | Token::Hash(..))
                    || (matches!(token, Token::Dimension(..))
                        && input.source.as_bytes().get(span.start as usize) == Some(&b'.'))
            };
            if at_name {
                let name = input.parse::<LessMixinName>()?;
                let name_span = name.span();
                let span = Span {
                    start: combinator
                        .as_ref()
                        .map_or(name_span.start, |combinator| combinator.span.start),
                    end: name_span.end,
                };
                children.push(LessMixinCalleeChild { span, name, combinator });
            } else {
                break;
            }
        }

        if let Some(last) = children.last() {
            span.end = last.span.end;
        }
        Ok(LessMixinCallee { span, children: children.into_arena_slice() })
    }
}

// A mixin definition: <mixin-name> ( <parameters> ) [ when <guard> ]? { <block> }
impl<'a> Parse<'a> for LessMixinDefinition<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let name = input.parse::<LessMixinName>()?;

        let params = input.parse_less_mixin_parameters()?;

        let guard = if input.cursor.peek()?.is_ident_raw(input.source, "when") {
            Some(input.parse()?)
        } else {
            None
        };

        let block = input.parse::<SimpleBlock>()?;

        let span = Span { start: name.span().start, end: block.span.end };

        Ok(LessMixinDefinition { span, name, params, guard, block })
    }
}

// <mixin-name> = <class-selector> | <id-selector>   ('.name' or '#name')
impl<'a> Parse<'a> for LessMixinName<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        match input.cursor.bump()? {
            // `.3D` — a digit-led name arrives as one <dimension-token>
            TokenWithSpan { token: Token::Dimension(..), span }
                if input.source.as_bytes().get(span.start as usize) == Some(&b'.') =>
            {
                let name_span = Span { start: span.start + 1, end: span.end };
                let raw = name_span.slice(input.source);
                Ok(LessMixinName::ClassSelector(ClassSelector {
                    name: InterpolableIdent::Literal(Ident { name: raw, span: name_span }),
                    span,
                }))
            }
            TokenWithSpan { token: Token::Dot(..), span: dot_span } => {
                let (ident, ident_span) = input.cursor.expect_ident_without_ws_or_comments()?;
                let ident = input.ident(ident, ident_span);
                let span = Span { start: dot_span.start, end: ident.span.end };
                Ok(LessMixinName::ClassSelector(ClassSelector {
                    name: InterpolableIdent::Literal(ident),
                    span,
                }))
            }
            token @ TokenWithSpan { token: Token::Hash(..), span } => {
                let hash = token.hash(input.source).unwrap();
                let raw = hash.raw;
                if raw.starts_with(|c: char| c.is_ascii_digit())
                    || matches!(raw.as_bytes(), [b'-'] | [b'-', b'0'..=b'9', ..])
                {
                    input
                        .recoverable_errors
                        .push(Error { kind: ErrorKind::InvalidIdSelectorName, span });
                }
                let name =
                    if hash.escaped { util::handle_escape_in(raw, input.allocator) } else { raw };
                let name_span = Span { start: span.start + 1, end: span.end };
                Ok(LessMixinName::IdSelector(IdSelector {
                    name: InterpolableIdent::Literal(Ident { name, span: name_span }),
                    span,
                }))
            }
            TokenWithSpan { token, span } => Err(Error {
                kind: ErrorKind::ExpectOneOf(vec![".", "<hash>"], token.symbol()),
                span,
            }),
        }
    }
}

// <mixin-parameter-name> = @<var> | $<prop>
impl<'a> Parse<'a> for LessMixinParameterName<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        if matches!(input.cursor.peek()?.token, Token::AtKeyword(..)) {
            input.parse().map(LessMixinParameterName::Variable)
        } else {
            input.parse().map(LessMixinParameterName::PropertyVariable)
        }
    }
}

// A namespaced value access: <callee> <lookups>   (e.g. `#ns.mixin()[@k]`)
impl<'a> Parse<'a> for LessNamespaceValue<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let callee = input.parse::<LessNamespaceValueCallee>()?;
        let callee_span = callee.span();

        let lookups = input.parse::<LessLookups>()?;
        util::assert_no_ws_or_comment(callee_span, lookups.span)?;

        let span = Span { start: callee_span.start, end: lookups.span.end };
        Ok(LessNamespaceValue { span, callee, lookups })
    }
}

// <namespace-value-callee> = <less-variable> | <mixin-call>
impl<'a> Parse<'a> for LessNamespaceValueCallee<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        if matches!(input.cursor.peek()?.token, Token::AtKeyword(..)) {
            input.parse().map(LessNamespaceValueCallee::LessVariable)
        } else {
            input.parse().map(LessNamespaceValueCallee::LessMixinCall)
        }
    }
}

// A negated value: '-' [ <variable> | <property-var> | ( <operation> ) ]
impl<'a> Parse<'a> for LessNegativeValue<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, minus_span) = input.cursor.expect_minus()?;
        let value = match input.cursor.peek()? {
            TokenWithSpan {
                token: Token::AtKeyword(..) | Token::At(..) | Token::DollarVar(..),
                span,
            } if minus_span.end == span.start => {
                let value = input.parse_component_value_atom()?;
                input.alloc(value)
            }
            TokenWithSpan { token: Token::LParen(..), span } if minus_span.end == span.start => {
                let value = ComponentValue::LessParenthesizedOperation(
                    input.parse_less_parenthesized_operation(/* allow_mixin_call */ true)?,
                );
                input.alloc(value)
            }
            TokenWithSpan { token, span } => {
                return Err(Error {
                    kind: ErrorKind::ExpectOneOf(vec!["<at-keyword>", "$var", "("], token.symbol()),
                    span: *span,
                });
            }
        };

        let span = Span { start: minus_span.start, end: value.span().end };
        Ok(LessNegativeValue { span, value })
    }
}

// The `%` keyword (e.g. the Less `percentage`/format context).
impl<'a> Parse<'a> for LessPercentKeyword {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, span) = input.cursor.expect_percent()?;
        Ok(LessPercentKeyword { span })
    }
}

// https://lesscss.org/features/#plugin-atrules-feature
//
// @plugin [ ( <args> ) ]? <plugin-path>
impl<'a> Parse<'a> for LessPlugin<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let mut start = None;

        let args = if let Some((_, span)) = input.cursor.eat_l_paren()? {
            start = Some(span.start);
            let args = input.parse_tokens_in_parens()?;
            input.cursor.expect_r_paren()?;
            Some(args)
        } else {
            None
        };

        let path = input.parse::<LessPluginPath>()?;
        let path_span = path.span();

        let span = Span { start: start.unwrap_or(path_span.start), end: path_span.end };
        Ok(LessPlugin { span, path, args })
    }
}

// <plugin-path> = <string> | <url>
impl<'a> Parse<'a> for LessPluginPath<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        if let Token::Str(..) = input.cursor.peek()?.token {
            input.parse().map(LessPluginPath::Str)
        } else {
            input.parse().map(LessPluginPath::Url)
        }
    }
}

// A property-as-variable interpolation: '${' <ident> '}'
impl<'a> Parse<'a> for LessPropertyInterpolation<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (dollar_lbrace_var, span) = input.cursor.expect_dollar_l_brace_var()?;
        Ok(LessPropertyInterpolation {
            name: input
                .ident(dollar_lbrace_var.ident, Span { start: span.start + 2, end: span.end - 1 }),
            span,
        })
    }
}

// https://lesscss.org/features/#merge-feature
//
// A property-merge flag after a property name: '+' (comma) | '+_' (space)
impl<'a> Parse<'a> for Option<LessPropertyMerge> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert!(matches!(input.syntax, Syntax::Less | Syntax::Css));

        match &input.cursor.peek()?.token {
            Token::Plus(..) => Ok(Some(LessPropertyMerge {
                kind: LessPropertyMergeKind::Comma,
                span: input.cursor.bump()?.span,
            })),
            Token::PlusUnderscore(..) => Ok(Some(LessPropertyMerge {
                kind: LessPropertyMergeKind::Space,
                span: input.cursor.bump()?.span,
            })),
            _ => Ok(None),
        }
    }
}

// https://lesscss.org/features/#variables-feature-properties-as-variables
//
// A property accessor: '$' <ident>
impl<'a> Parse<'a> for LessPropertyVariable<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (dollar_var, span) = input.cursor.expect_dollar_var()?;
        Ok(LessPropertyVariable {
            name: input.ident(dollar_var.ident, Span { start: span.start + 1, end: span.end }),
            span,
        })
    }
}

// https://lesscss.org/features/#variables-feature
//
// A variable reference: '@' <ident>
impl<'a> Parse<'a> for LessVariable<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (at_keyword, span) = input.cursor.expect_at_keyword()?;
        Ok(LessVariable {
            name: input.ident(at_keyword.ident, Span { start: span.start + 1, end: span.end }),
            span,
        })
    }
}

// A detached-ruleset call: '@' <ident> '(' ')'
impl<'a> Parse<'a> for LessVariableCall<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let variable = input.parse::<LessVariable>()?;
        input.cursor.expect_l_paren_without_ws_or_comments()?;
        let (_, Span { end, .. }) = input.cursor.expect_r_paren()?;

        let span = Span { start: variable.span.start, end };
        Ok(LessVariableCall { span, variable })
    }
}

// A variable declaration: '@' <ident> ':' <value>
impl<'a> Parse<'a> for LessVariableDeclaration<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        debug_assert_eq!(input.syntax, Syntax::Less);

        let name = input.parse::<LessVariable>()?;
        let (_, colon_span) = input.cursor.expect_colon()?;
        let (value, value_is_raw) = if matches!(input.cursor.peek()?.token, Token::LBrace(..)) {
            (ComponentValue::LessDetachedRuleset(input.parse()?), false)
        } else {
            let typed = input.try_parse(|p| {
                p.with_state(ParserState {
                    less_ctx: p.state.less_ctx | LESS_CTX_ALLOW_DIV,
                    ..p.state.clone()
                })
                .parse_maybe_less_list(/* allow_comma */ true)
            });
            let (value, value_is_raw) = match typed {
                Ok(value) => (value, false),
                // No typed value: only then does less.js `permissiveValue` take any
                // balanced token run (`@this: () => { ... };`), and only one ending in `;`
                Err(error) => {
                    let start = input.cursor.peek()?.span.start;
                    let values = input
                        .parse_declaration_value_tokens(/* stop_at_top_level_brace */ false)?;
                    let end = values.last().map(|v| v.span().end);
                    if !matches!(input.cursor.peek()?.token, Token::Semicolon(..)) {
                        return Err(error);
                    }
                    let Some(end) = end else {
                        return Err(error);
                    };
                    let list = LessList {
                        elements: values.into_arena_slice(),
                        comma_spans: None,
                        span: Span { start, end },
                    };
                    (ComponentValue::LessList(list), true)
                }
            };
            // less.js `declaration`: a value that stops short of the statement boundary is
            // no declaration (it backtracks): `@page :first {` is an at-rule, not `@page`
            // with the value `first`, even with a `;` somewhere later
            if !matches!(
                &input.cursor.peek()?.token,
                Token::Semicolon(..) | Token::RBrace(..) | Token::Eof(..)
            ) {
                let span = input.cursor.peek()?.span;
                return Err(Error { kind: ErrorKind::TryParseError, span });
            }
            (value, value_is_raw)
        };
        let span = Span { start: name.span.start, end: value.span().end };
        Ok(LessVariableDeclaration { span, name, colon_span, value, value_is_raw })
    }
}

// A variable interpolation: '@{' <ident> '}'
impl<'a> Parse<'a> for LessVariableInterpolation<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (at_lbrace_var, span) = input.cursor.expect_at_l_brace_var()?;
        Ok(LessVariableInterpolation {
            name: input
                .ident(at_lbrace_var.ident, Span { start: span.start + 2, end: span.end - 1 }),
            span,
        })
    }
}

// A variable-variable (indirection): '@@' <ident>
impl<'a> Parse<'a> for LessVariableVariable<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let (_, at_span) = input.cursor.expect_at()?;
        let variable = input.parse::<LessVariable>()?;
        util::assert_no_ws_or_comment(at_span, variable.span)?;

        let span = Span { start: at_span.start, end: variable.span.end };
        Ok(LessVariableVariable { span, variable })
    }
}

fn wrap_less_mixin_params_into_less_list<'a>(
    allocator: &'a oxc_allocator::Allocator,
    params: &mut oxc_allocator::Vec<'a, LessMixinParameter<'a>>,
    comma_spans: oxc_allocator::Vec<'a, Span>,
    index: usize,
) -> Result<(), ErrorKind> {
    if let [first, .., last] = &params[index..] {
        let span = Span { start: first.span().start, end: last.span().end };
        // `@margin: 2, 2, 2, 2; ...` — a named parameter followed by plain
        // values is one parameter whose default is the comma list. Two named
        // parameters in one comma group stay rejected
        // (`.mixin(@a: 5, @b: 6; @c: 7)`), as in less.js.
        let named_head = matches!(
            &params[index],
            LessMixinParameter::Named(LessMixinNamedParameter { value: Some(..), .. })
        ) && params.len() - index > 1;
        let mut drained = params.drain(index..);
        let head = if named_head { drained.next() } else { None };
        let mut elements = oxc_allocator::Vec::with_capacity_in(drained.len() + 1, &allocator);
        let head = match head {
            Some(LessMixinParameter::Named(LessMixinNamedParameter {
                name,
                value: Some(default),
                ..
            })) => {
                elements.push(default.value);
                Some((name, default.colon_span))
            }
            _ => None,
        };
        for param in drained {
            if let LessMixinParameter::Unnamed(LessMixinUnnamedParameter { value, .. }) = param {
                elements.push(value);
            } else {
                // reject code like this:
                // .mixin(@a: 5, @b: 6; @c: 7) {}
                // .mixin(@a: 5; @b: 6, @c: 7) {}
                return Err(ErrorKind::MixedDelimiterKindInLessMixin);
            }
        }
        debug_assert!(comma_spans.len() < elements.len());
        let list_span =
            Span { start: elements.first().map_or(span.start, |v| v.span().start), end: span.end };
        let list = ComponentValue::LessList(LessList {
            elements: elements.into_arena_slice(),
            comma_spans: Some(comma_spans.into_arena_slice()),
            span: list_span,
        });
        params.push(match head {
            Some((name, colon_span)) => LessMixinParameter::Named(LessMixinNamedParameter {
                span: Span { start: name.span().start, end: span.end },
                name,
                value: Some(LessMixinNamedParameterDefaultValue {
                    colon_span,
                    value: list,
                    span: list_span,
                }),
            }),
            None => LessMixinParameter::Unnamed(LessMixinUnnamedParameter { value: list, span }),
        });
    }
    Ok(())
}

fn wrap_less_mixin_args_into_less_list<'a>(
    allocator: &'a oxc_allocator::Allocator,
    args: &mut oxc_allocator::Vec<'a, LessMixinArgument<'a>>,
    comma_spans: oxc_allocator::Vec<'a, Span>,
    index: usize,
) -> Result<(), ErrorKind> {
    if let [first, .., last] = &args[index..] {
        let span = Span { start: first.span().start, end: last.span().end };
        // `@a : d, e; @b : f` — a named argument followed by plain values is
        // one named argument whose value is the comma list; its trailing
        // values fold into it. Two named arguments in one comma group stay
        // rejected (`.mixin(@a: 5, @b: 6; @c: 7)`), as in less.js.
        let named_head =
            matches!(&args[index], LessMixinArgument::Named(..)) && args.len() - index > 1;
        let mut drained = args.drain(index..);
        let head = if named_head { drained.next() } else { None };
        let mut elements = oxc_allocator::Vec::with_capacity_in(drained.len() + 1, &allocator);
        let mut head = match head {
            Some(LessMixinArgument::Named(named)) => {
                elements.push(named.value);
                Some((named.name, named.colon_span))
            }
            _ => None,
        };
        for arg in drained {
            if let LessMixinArgument::Value(value) = arg {
                elements.push(value);
            } else {
                // reject code like this:
                // .mixin(@a: 5, @b: 6; @c: 7) {}
                // .mixin(@a: 5; @b: 6, @c: 7) {}
                return Err(ErrorKind::MixedDelimiterKindInLessMixin);
            }
        }
        debug_assert!(comma_spans.len() < elements.len());
        let list_span =
            Span { start: elements.first().map_or(span.start, |v| v.span().start), end: span.end };
        let list = ComponentValue::LessList(LessList {
            elements: elements.into_arena_slice(),
            comma_spans: Some(comma_spans.into_arena_slice()),
            span: list_span,
        });
        args.push(match head.take() {
            Some((name, colon_span)) => LessMixinArgument::Named(LessMixinNamedArgument {
                span: Span { start: name.span().start, end: span.end },
                name,
                colon_span,
                value: list,
            }),
            None => LessMixinArgument::Value(list),
        });
    }
    Ok(())
}

fn can_be_division_operand(left: &ComponentValue) -> bool {
    matches!(
        left,
        ComponentValue::LessVariable(..)
            | ComponentValue::LessPropertyVariable(..)
            | ComponentValue::LessBinaryOperation(..)
            | ComponentValue::LessParenthesizedOperation(..)
    )
}

/// Whether the byte at `pos` in `source` is ASCII whitespace. Used to tell a
/// `+`/`-` binary operator (followed by whitespace) from a value sign.
fn is_followed_by_whitespace(source: &str, pos: u32) -> bool {
    source.as_bytes().get(pos as usize).is_some_and(u8::is_ascii_whitespace)
}

/// Whether a less.js `operand` can start at `pos` (a number, a name, a call, `@var`, `$prop`, `(`, a color, `~"..."`).
/// After a glued sign, lessc otherwise reads no subtraction: `1-;` is `1` `-`, and the sign of `1+"t"` is dropped.
fn starts_less_operand(source: &str, pos: u32) -> bool {
    let bytes = source.as_bytes();
    bytes.get(pos as usize).is_some_and(|&b| match b {
        // Only as a signed number or a negation (`1+-1`, `1+-@a`), not a lone `-` (`1+-;`)
        b'+' | b'-' => bytes
            .get(pos as usize + 1)
            .is_some_and(|b| matches!(b, b'0'..=b'9' | b'.' | b'@' | b'$' | b'(')),
        _ => {
            b.is_ascii_alphanumeric()
                || !b.is_ascii()
                || matches!(b, b'_' | b'\\' | b'.' | b'@' | b'$' | b'(' | b'#' | b'~')
        }
    })
}

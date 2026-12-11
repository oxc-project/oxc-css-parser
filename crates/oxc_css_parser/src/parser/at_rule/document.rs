use super::Parser;
use crate::{Parse, ast::*, error::PResult};

// https://developer.mozilla.org/en-US/docs/Web/CSS/@document
//
// Non-standard (dropped from css-conditional); a comma-separated matcher list:
// @document <matcher> [ , <matcher> ]* { <rule-list> }
impl<'a> Parse<'a> for DocumentPrelude<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        let first = input.parse::<DocumentPreludeMatcher>()?;
        let mut span = first.span();

        let mut matchers = input.vec1(first);
        let mut comma_spans = input.vec();
        while let Some((_, comma_span)) = input.cursor.eat_comma()? {
            comma_spans.push(comma_span);
            matchers.push(input.parse()?);
        }
        debug_assert_eq!(comma_spans.len() + 1, matchers.len());

        if let Some(last) = matchers.last() {
            span.end = last.span().end;
        }
        Ok(DocumentPrelude {
            span,
            matchers: matchers.into_arena_slice(),
            comma_spans: comma_spans.into_arena_slice(),
        })
    }
}

// <matcher> = <url>
//           | url-prefix( <string> ) | domain( <string> )
//           | media-document( <string> ) | regexp( <string> )
impl<'a> Parse<'a> for DocumentPreludeMatcher<'a> {
    fn parse(input: &mut Parser<'a>) -> PResult<Self> {
        if let Ok(url) = input.try_parse(Url::parse) {
            Ok(DocumentPreludeMatcher::Url(url))
        } else {
            input.parse().map(DocumentPreludeMatcher::Function)
        }
    }
}

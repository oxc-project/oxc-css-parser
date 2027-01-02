# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.31](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.30...oxc-css-parser-v0.0.31) - 2026-12-30

### Fixed

- *(tokenizer)* avoid UB when parsing An+B integers ([#265](https://github.com/oxc-project/oxc-css-parser/pull/265))
- *(tokenizer)* don't split multi-byte UTF-8 characters on error ([#266](https://github.com/oxc-project/oxc-css-parser/pull/266))
- *(tokenizer)* don't panic on a `-` that starts no ident ([#264](https://github.com/oxc-project/oxc-css-parser/pull/264))

## [0.0.30](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.29...oxc-css-parser-v0.0.30) - 2026-12-25

### Fixed

- *(parser)* accept a css-in-js placeholder as an attribute selector name ([#259](https://github.com/oxc-project/oxc-css-parser/pull/259))

### Other

- *(benchmark)* replace CodSpeed with Seabed's Valgrind cycle estimates ([#254](https://github.com/oxc-project/oxc-css-parser/pull/254))
- *(benchmark)* count instructions with Seabed ([#252](https://github.com/oxc-project/oxc-css-parser/pull/252))

## [0.0.29](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.28...oxc-css-parser-v0.0.29) - 2026-12-11

### Fixed

- *(parser)* read a control directive's condition as a list, as dart-sass does ([#247](https://github.com/oxc-project/oxc-css-parser/pull/247))

### Other

- *(ast)* [**breaking**] shrink the AST and move its lists to the arena at exact length ([#248](https://github.com/oxc-project/oxc-css-parser/pull/248))

## [0.0.28](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.27...oxc-css-parser-v0.0.28) - 2026-12-11

### Fixed

- *(parser)* read a sign glued after a comment as an operator, as dart-sass and less.js do ([#245](https://github.com/oxc-project/oxc-css-parser/pull/245))

## [0.0.27](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.26...oxc-css-parser-v0.0.27) - 2026-12-11

### Added

- *(parser)* [**breaking**] keep an interpolation's `#{...}` span, end a `url()` at its `)`, and cover `@forward`'s clauses ([#244](https://github.com/oxc-project/oxc-css-parser/pull/244))

### Fixed

- *(parser)* report a raw value's group left open at a stray closer ([#237](https://github.com/oxc-project/oxc-css-parser/pull/237))

### Other

- *(tokenizer)* scan by index instead of a peekable byte iterator ([#243](https://github.com/oxc-project/oxc-css-parser/pull/243))
- *(parser)* skip the qualified rule attempt for a `prop: value` statement ([#242](https://github.com/oxc-project/oxc-css-parser/pull/242))

## [0.0.26](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.25...oxc-css-parser-v0.0.26) - 2026-12-03

### Fixed

- *(parser)* stop re-parsing nested unclosed functions exponentially ([#234](https://github.com/oxc-project/oxc-css-parser/pull/234))

## [0.0.25](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.24...oxc-css-parser-v0.0.25) - 2026-12-02

### Fixed

- *(parser/less)* [**breaking**] read a mixin path without parens or lookups in a value as text, as less.js does ([#231](https://github.com/oxc-project/oxc-css-parser/pull/231))

## [0.0.24](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.23...oxc-css-parser-v0.0.24) - 2026-11-27

### Fixed

- *(parser/scss)* parse an uppercase at-rule as an unknown one, as dart-sass does ([#226](https://github.com/oxc-project/oxc-css-parser/pull/226))

## [0.0.23](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.22...oxc-css-parser-v0.0.23) - 2026-11-27

### Fixed

- *(parser)* end a Less dimension unit at `-`, as less.js does ([#224](https://github.com/oxc-project/oxc-css-parser/pull/224))
- *(parser)* read a Less `+`/`-` glued to its left operand as a binary operator ([#223](https://github.com/oxc-project/oxc-css-parser/pull/223))
- *(parser)* keep a bare ident after Less `@media ... and`, as less.js does ([#222](https://github.com/oxc-project/oxc-css-parser/pull/222))
- *(parser)* parse SCSS `@IMPORT` as an unknown at-rule, as dart-sass does ([#221](https://github.com/oxc-project/oxc-css-parser/pull/221))
- *(parser)* span a `@supports` `selector()` term from its name to its `)` ([#220](https://github.com/oxc-project/oxc-css-parser/pull/220))

### Other

- *(parser)* use oxfmt's css-in-js placeholder name in examples and tests ([#215](https://github.com/oxc-project/oxc-css-parser/pull/215))
- inherit workspace lints in `crates/oxc_css_parser` ([#213](https://github.com/oxc-project/oxc-css-parser/pull/213))
- *(rust)* bump toolchain to 1.100.0 and MSRV to 1.98.0 ([#211](https://github.com/oxc-project/oxc-css-parser/pull/211))

## [0.0.22](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.21...oxc-css-parser-v0.0.22) - 2026-11-12

### Fixed

- *(parser)* support invaild supports selector() ([#210](https://github.com/oxc-project/oxc-css-parser/pull/210))
- *(parser)* parse Less from|tp in keyframes as selector ([#207](https://github.com/oxc-project/oxc-css-parser/pull/207))

## [0.0.21](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.20...oxc-css-parser-v0.0.21) - 2026-11-09

### Fixed

- *(parser)* [**breaking**] allow % as Less selector ([#206](https://github.com/oxc-project/oxc-css-parser/pull/206))
- *(parser)* allow whitespace between Less `~` and its string ([#203](https://github.com/oxc-project/oxc-css-parser/pull/203))

## [0.0.20](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.19...oxc-css-parser-v0.0.20) - 2026-11-04

### Added

- *(parser)* support Vue SFC style selectors ([#201](https://github.com/oxc-project/oxc-css-parser/pull/201))

## [0.0.19](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.18...oxc-css-parser-v0.0.19) - 2026-11-02

### Other

- *(parser)* [**breaking**] return value from span() ([#199](https://github.com/oxc-project/oxc-css-parser/pull/199))
- *(parser)* [**breaking**] remove unused token-to-AST conversions ([#198](https://github.com/oxc-project/oxc-css-parser/pull/198))
- *(parser)* [**breaking**] use `u32` for `Span { start, end }` ([#197](https://github.com/oxc-project/oxc-css-parser/pull/197))
- consolidate docs into AGENTS.md ([#194](https://github.com/oxc-project/oxc-css-parser/pull/194))

## [0.0.18](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.17...oxc-css-parser-v0.0.18) - 2026-10-22

### Fixed

- *(parser)* allow dimension as property name in Less ([#191](https://github.com/oxc-project/oxc-css-parser/pull/191))

## [0.0.17](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.16...oxc-css-parser-v0.0.17) - 2026-10-13

### Added

- *(parser)* [**breaking**] interpololate css-in-js placeholder as like scss \#\{\} ([#186](https://github.com/oxc-project/oxc-css-parser/pull/186))

## [0.0.16](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.15...oxc-css-parser-v0.0.16) - 2026-10-02

### Added

- *(parser)* add `block_contents` option to parse the root as a block's contents in css-in-md ([#179](https://github.com/oxc-project/oxc-css-parser/pull/179))

## [0.0.15](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.14...oxc-css-parser-v0.0.15) - 2026-09-10

### Fixed

- *(tokenizer,parser)* misc fixes for less-test-suite ([#170](https://github.com/oxc-project/oxc-css-parser/pull/170))

## [0.0.14](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.13...oxc-css-parser-v0.0.14) - 2026-09-07

### Fixed

- *(parser)* keep declarations and raw-prelude rules whole in CSS/Scss ([#166](https://github.com/oxc-project/oxc-css-parser/pull/166))

## [0.0.13](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.12...oxc-css-parser-v0.0.13) - 2026-08-31

### Added

- *(parser)* accept declaration-shaped raw-prelude qualified rules in CSS ([#162](https://github.com/oxc-project/oxc-css-parser/pull/162))

### Fixed

- *(parser)* accept case-insensitive dash-digit An+B forms (2N-1) ([#161](https://github.com/oxc-project/oxc-css-parser/pull/161))

## [0.0.12](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.11...oxc-css-parser-v0.0.12) - 2026-08-27

### Fixed

- *(parser)* correct signed-value handling in Less operations and Sass calculations ([#158](https://github.com/oxc-project/oxc-css-parser/pull/158))

## [0.0.11](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.10...oxc-css-parser-v0.0.11) - 2026-08-04

### Fixed

- *(parser)* fallback to raw tokens when unknown at prelude ([#146](https://github.com/oxc-project/oxc-css-parser/pull/146))

## [0.0.10](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.9...oxc-css-parser-v0.0.10) - 2026-07-30

### Fixed

- *(parser)* stop leaking the internal error ([#140](https://github.com/oxc-project/oxc-css-parser/pull/140))
- *(parser)* accept substituted container ([#139](https://github.com/oxc-project/oxc-css-parser/pull/139))

### Other

- *(ast)* box the fat `SimpleSelector`, `MediaFeature` and `MediaQuery` variants ([#138](https://github.com/oxc-project/oxc-css-parser/pull/138))

## [0.0.9](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.8...oxc-css-parser-v0.0.9) - 2026-07-21

### Fixed

- *(parser)* parse `:host` and `:host-context` args as selector list ([#130](https://github.com/oxc-project/oxc-css-parser/pull/130))

### Other

- *(ast)* [**breaking**] remove unused `PseudoClassSelectorArgKind::CompoundSelector` ([#131](https://github.com/oxc-project/oxc-css-parser/pull/131))

## [0.0.8](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.7...oxc-css-parser-v0.0.8) - 2026-07-20

### Fixed

- *(parser)* keep a newline-separated colon out of a statement-position placeholder declaration ([#129](https://github.com/oxc-project/oxc-css-parser/pull/129))

### Other

- update sponsor section

## [0.0.7](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.6...oxc-css-parser-v0.0.7) - 2026-07-12

### Added

- *(parser)* accept functional pseudo-pages (@page::slot()) ([#121](https://github.com/oxc-project/oxc-css-parser/pull/121))
- *(parser)* allow multiple idents in ::part() ([#119](https://github.com/oxc-project/oxc-css-parser/pull/119))
- *(parser)* support scroll-driven keyframe timeline-range selectors ([#118](https://github.com/oxc-project/oxc-css-parser/pull/118))
- *(parser)* accept empty @scope () roots and limits ([#117](https://github.com/oxc-project/oxc-css-parser/pull/117))
- *(parser)* support name-only and general-enclosed @container queries ([#116](https://github.com/oxc-project/oxc-css-parser/pull/116))

### Fixed

- *(parser)* don't report an error for @color-profile device-cmyk ([#120](https://github.com/oxc-project/oxc-css-parser/pull/120))

### Other

- replace guarded single-arm matches with let chains ([#113](https://github.com/oxc-project/oxc-css-parser/pull/113))
- remove redundant clone on Copy type Span ([#112](https://github.com/oxc-project/oxc-css-parser/pull/112))
- set MSRV to 1.95.0 ([#111](https://github.com/oxc-project/oxc-css-parser/pull/111))

## [0.0.6](https://github.com/oxc-project/oxc-css-parser/compare/oxc-css-parser-v0.0.5...oxc-css-parser-v0.0.6) - 2026-07-08

### Added

- *(parser)* report spec parse errors via recoverable_errors ([#94](https://github.com/oxc-project/oxc-css-parser/pull/94))

### Other

- mention raffia fork ([#106](https://github.com/oxc-project/oxc-css-parser/pull/106))
- remove redundant clones on Copy types ([#100](https://github.com/oxc-project/oxc-css-parser/pull/100))
- *(parser)* compact CSS token data ([#98](https://github.com/oxc-project/oxc-css-parser/pull/98))
- import ast_generated as a module instead of include! ([#97](https://github.com/oxc-project/oxc-css-parser/pull/97))
- place span first in ast structs ([#96](https://github.com/oxc-project/oxc-css-parser/pull/96))
- tokenize over bytes instead of CharIndices ([#95](https://github.com/oxc-project/oxc-css-parser/pull/95))
- remove changelog
- clean up codebase and fix svmin/svmax classification ([#89](https://github.com/oxc-project/oxc-css-parser/pull/89))
- normalize README sponsor section

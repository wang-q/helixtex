# Change Log

## Unreleased - ReleaseDate

- Extract the mathematical TeX parser from HelixLang. Parse formulas into
  a syntax tree with source locations, explicit command and environment
  checks, and limits on recursion and macro expansion.
- Add a standalone example, public API tests and offline package checks.
- Reject misplaced limit controls, invalid fraction styles and invalid
  delimiters in general fractions and scalable fences.
- Preserve UTF-8 positions across leading whitespace, math wrappers and
  Unicode scripts. Retain outer accents on bases with combining marks.
- Exercise every public command in context and add regression tests for
  formula structure, Unicode mappings, diagnostics and resource limits.

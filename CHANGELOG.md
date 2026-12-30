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
- Group command handlers by family and describe arguments with typed
  signatures. Parse infix fractions and closing delimiters directly.
- Allow multiline single-column subscripts with \substack outside
  matrices while keeping row breaks scoped to their containing array.
- Keep trailing empty cells in arrays and avoid adding a row after a
  final break in small matrices and substacks.
- Preserve double separators in \Braket and \Set for both || and \|.
- Keep adjacent groups intact in optional arguments. Reject split digits
  and exponential notation in braced dimensions.
- Anchor generated symbols to their macro calls and keep argument spans
  relative to the source formula, including nested expansions.
- Keep combining marks when decoding Unicode scripts. Reject unsupported
  marked digits instead of silently discarding their marks.
- End comments at CR, LF or CRLF and preserve trailing control spaces.
- Preserve binary and relation spacing for bold symbols. Choose the same
  contextual dots for Unicode operators and their command forms.
- Test macro argument copies, scoped styles, nested arrays, fence ownership,
  malformed arguments and depth accounting across adjacent arguments.
- Check shared TeX inputs from seven reference suites against the math
  subset and audit the offline corpus for missing cases.
- Reject unescaped closing braces and alignment separators in place of
  required arguments, reporting the original byte position.
- Document formula syntax by topic, tree traversal, source ranges and
  resource limits. Exercise the command tables and compile the integration
  guide against the packaged crate.

# Change Log

## Unreleased - ReleaseDate

## 0.1.1 - 2026-12-31

- Expand `\ce` and `\cesplit` in formulas and captions using the bundled
  mhchem 4.10 definitions with `version=4`. Preserve original byte ranges
  and return ordinary math nodes. Hosts can pass the argument of `\ce`
  directly to `fragment::parse_argument`.
- Keep separate byte ranges for charge signs and reaction operators in
  `\ce`, including repeated ions in the labels above and below an arrow.
- Limit the package interpreter to bundled definitions. Check source
  commands and split replacements before evaluation and share a work
  limit across each fragment. Include the upstream license and provenance.

- Add `parse_fragment` for text and math input. Both modes parse complete
  formulas with the same grammar as `parse`. Fragments retain the original
  source, delimiter styles, formula ranges and parsed nodes. Errors refer
  to UTF-8 bytes in the entire fragment.
- Parse scoped text styles, paragraph breaks, boxes, `tabular`, `itemize`
  and `enumerate`. Check text and math commands in their own contexts and
  limit the combined work of formulas and table rules.
- Point formula errors without a more specific span at the innermost
  command. Report mismatched environments at the closing `\end`.
- Parse `array` with `l`, `c`, `r` columns, repeated vertical rules, horizontal
  rules and signed row gaps. Report invalid preamble tokens and excess
  cells at their original UTF-8 offsets. Count repeated rules in the
  formula work limit.
- Parse `\mbox` as a text-style group inside a formula. Preserve word
  spaces, escaped symbols and the source ranges of punctuation ligatures.
  Inline `$…$` groups have local delimiters and alignment while sharing
  nesting and expansion limits with the enclosing formula.

## 0.1.0 - 2026-12-30

HelixTeX is the standalone mathematical TeX parser extracted from HelixLang.
It requires Rust 1.97.1 or later and uses only the standard library.

### Parsing formulas

- Parse one formula with `helixtex::parse` into an owned `Vec<ParseNode>`.
  The caller handles fonts, layout and drawing.
- Represent fractions, roots, scripts, accents, operators, delimiters,
  matrices and aligned equations as structured nodes.
- Preserve empty trailing cells, support multiline subscripts with
  `\substack` and distinguish single and double separators in `\Braket`
  and `\Set`.
- Handle Unicode scripts and combining accents. Preserve operator spacing
  in bold expressions and select contextual dots for Unicode operators.

### Input and diagnostics

- Check command and environment allowlists before accepting a formula.
  Document commands, user-defined macros, HTML and chemistry extensions
  are outside the supported subset.
- Report malformed arguments, mismatched delimiters, invalid dimensions,
  misplaced limits and invalid fraction styles as errors.
- Track UTF-8 byte ranges in the original input across math wrappers and
  macro expansion. Generated symbols can share a macro call's range.
- Limit nesting, macro expansion and estimated layout work per formula.

### Examples and verification

- Inspect a syntax tree with `cargo run --locked --example parse`.
  The integration guide covers traversal, source ranges and resource limits.
- Exercise every public command, check shared inputs from seven reference
  suites offline and verify the guide examples against the packaged crate.

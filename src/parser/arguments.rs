use super::Parser;
use crate::functions::FUNCTIONS;
use crate::parse_node::Measurement;
use crate::registry::{self, ArgType, FunctionContext};
use crate::{Mode, ParseError, ParseNode, ParseResult, SourceLocation, Token};
impl Parser<'_> {
    // ── Group parsing ───────────────────────────────────────────────────

    /// Parse a group: braced expression, function call, or single symbol.
    pub(super) fn parse_group(
        &mut self,
        name: &str,
        break_on_token_text: Option<&str>,
    ) -> ParseResult<Option<ParseNode>> {
        self.parse_group_impl(name, break_on_token_text, false)
    }

    pub(crate) fn parse_structural_group(
        &mut self,
        name: &str,
        break_on_token_text: Option<&str>,
    ) -> ParseResult<Option<ParseNode>> {
        let _guard = self
            .depth_budget
            .enter()
            .map_err(|_| ParseError::recursion_limit_exceeded())?;
        self.parse_group_impl(name, break_on_token_text, true)
    }

    pub(crate) fn parse_delimiter_group(&mut self, name: &str) -> ParseResult<ParseNode> {
        let first_token = self.fetch()?;
        let text = first_token.text.clone();

        if text == "{" || text == "\\begingroup" {
            self.parse_structural_group(name, None)?
        } else {
            self.parse_symbol_inner()?
        }
        .ok_or_else(|| ParseError::new(format!("Expected delimiter as {name}"), Some(&first_token)))
    }

    fn parse_group_impl(
        &mut self,
        name: &str,
        break_on_token_text: Option<&str>,
        depth_already_counted: bool,
    ) -> ParseResult<Option<ParseNode>> {
        let first_token = self.fetch()?;
        let text = first_token.text.clone();

        // A missing unbraced argument cannot borrow its enclosing delimiter.
        if matches!(text.as_str(), "}" | "&") {
            return Err(ParseError::new(
                format!("Expected group as {name}"),
                Some(&first_token),
            ));
        }
        if text == "{" || text == "\\begingroup" {
            self.consume();
            let group_end = if text == "{" { "}" } else { "\\endgroup" };

            if !depth_already_counted && self.depth_budget.ensure_additional(1).is_err() {
                return Err(ParseError::recursion_limit_exceeded());
            }

            let result: ParseResult<_> = (|| {
                let expression = if depth_already_counted {
                    self.parse_expression_impl(false, Some(group_end))?
                } else {
                    self.parse_expression(false, Some(group_end))?
                };
                let last_token = self.expect(group_end, true)?;
                Ok((expression, last_token))
            })();
            let (expression, last_token) = result?;

            let loc = Some(SourceLocation::range(&first_token.loc, &last_token.loc));
            let semisimple = if text == "\\begingroup" {
                Some(true)
            } else {
                None
            };

            Ok(Some(ParseNode::OrdGroup {
                mode: self.mode,
                body: expression,
                semisimple,
                loc,
            }))
        } else {
            // Prefer a specific argument or nested command span over its caller.
            let function =
                self.parse_function(break_on_token_text, name)
                    .map_err(|mut error| {
                        error.loc.get_or_insert_with(|| first_token.loc.clone());
                        error
                    })?;
            let result = match function {
                some @ Some(_) => some,
                None => self.parse_symbol_inner()?,
            };

            if result.is_none()
                && text.starts_with('\\')
                && !matches!(text.as_str(), "\\limits" | "\\nolimits")
            {
                return Err(ParseError::new(
                    format!("Undefined control sequence: {}", text),
                    Some(&first_token),
                ));
            }

            Ok(result)
        }
    }

    // ── Function parsing ────────────────────────────────────────────────

    /// Try to parse a function call. Returns None if not a function.
    fn parse_function(
        &mut self,
        break_on_token_text: Option<&str>,
        name: &str,
    ) -> ParseResult<Option<ParseNode>> {
        let token = self.fetch()?;
        let func = token.text.clone();

        let func_data = match FUNCTIONS.get(func.as_str()) {
            Some(f) => f,
            None => return Ok(None),
        };

        self.consume();

        if name != "atom" && !func_data.allowed_in_argument {
            return Err(ParseError::new(
                format!("Got function '{func}' with no arguments as {name}"),
                Some(&token),
            ));
        }
        if self.mode == Mode::Text && !func_data.allowed_in_text {
            return Err(ParseError::new(
                format!("Can't use function '{func}' in text mode"),
                Some(&token),
            ));
        }
        let (args, opt_args) = self.parse_arguments(&func, func_data)?;
        let mut ctx = FunctionContext {
            func_name: func,
            parser: self,
            break_on_token_text: break_on_token_text.map(str::to_owned),
        };
        (func_data.handler)(&mut ctx, args, opt_args).map(Some)
    }

    /// Parse the arguments for a function.
    fn parse_arguments(
        &mut self,
        func: &str,
        func_data: &registry::FunctionSpec,
    ) -> ParseResult<(Vec<ParseNode>, Vec<Option<ParseNode>>)> {
        let mut opt_args = Vec::with_capacity(func_data.optional.len());
        let mut args = Vec::with_capacity(func_data.required.len());
        if func_data.optional.is_empty() && func_data.required.is_empty() {
            return Ok((args, opt_args));
        }
        let name = format!("argument to '{func}'");
        for &kind in func_data.optional {
            opt_args.push(self.parse_group_of_type(&name, kind, true)?);
        }
        for &kind in func_data.required {
            let kind = match kind {
                ArgType::Radicand if matches!(opt_args.first(), Some(None)) => ArgType::Primitive,
                other => other,
            };
            let arg = self
                .parse_group_of_type(&name, kind, false)?
                .ok_or_else(|| ParseError::msg(format!("Expected group as {name}")))?;
            args.push(arg);
        }
        Ok((args, opt_args))
    }

    fn parse_group_of_type(
        &mut self,
        name: &str,
        arg_type: ArgType,
        optional: bool,
    ) -> ParseResult<Option<ParseNode>> {
        match arg_type {
            ArgType::Size => {
                Ok(self
                    .parse_dimension(optional)?
                    .map(|(value, is_blank)| ParseNode::Size {
                        mode: self.mode,
                        value,
                        is_blank,
                        loc: None,
                    }))
            }
            ArgType::Primitive => self.parse_structural_group(name, None),
            ArgType::Delimiter => self.parse_delimiter_group(name).map(Some),
            ArgType::Math => self.parse_argument_group(optional, Some(Mode::Math)),
            ArgType::Text => self.parse_argument_group(optional, Some(Mode::Text)),
            ArgType::HBox => {
                let group = self.parse_argument_group(optional, Some(Mode::Text))?;
                match group {
                    Some(g) => Ok(Some(ParseNode::Styling {
                        mode: g.mode(),
                        style: crate::parse_node::StyleStr::Text,
                        body: vec![g],
                        loc: None,
                    })),
                    None => Ok(None),
                }
            }
            ArgType::Radicand | ArgType::Original => self.parse_argument_group(optional, None),
        }
    }

    /// Parse a size group (e.g., "3pt", "1em").
    pub(crate) fn parse_dimension(
        &mut self,
        optional: bool,
    ) -> ParseResult<Option<(Measurement, bool)>> {
        let mut is_blank = false;

        self.gullet.consume_spaces();
        let res = if !optional && self.gullet.future().text != "{" {
            Some(self.parse_regex_group("size")?)
        } else {
            self.parse_string_group("size", optional)?
        };

        let res = match res {
            Some(r) => r,
            None => return Ok(None),
        };

        let mut text = res.text.clone();
        if !optional && text.is_empty() {
            text = "0pt".to_string();
            is_blank = true;
        }

        let text = text.trim();
        let invalid = || ParseError::new(format!("Invalid size: '{}'", text), Some(&res));
        let (num, unit) = text
            .split_at_checked(text.len().checked_sub(2).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        // Braced sizes follow the same decimal grammar as bare sizes.
        if !size_prefix(text) {
            return Err(invalid());
        }
        let number = num.replace(' ', "").parse::<f64>().map_err(|_| invalid())?;
        if !number.is_finite() {
            return Err(invalid());
        }
        if !is_valid_unit(unit) {
            return Err(ParseError::new(
                format!("Invalid unit: '{}'", unit),
                Some(&res),
            ));
        }

        Ok(Some((
            Measurement {
                number,
                unit: unit.to_string(),
            },
            is_blank,
        )))
    }

    pub(crate) fn row_gap(&mut self) -> ParseResult<Option<Measurement>> {
        if self.gullet.future().text != "[" {
            return Ok(None);
        }
        Ok(self.parse_dimension(true)?.map(|(value, _)| value))
    }

    fn parse_string_group(
        &mut self,
        _mode_name: &str,
        optional: bool,
    ) -> ParseResult<Option<Token>> {
        let arg_token = self.gullet.scan_argument(optional)?;
        let arg_token = match arg_token {
            Some(t) => t,
            None => return Ok(None),
        };

        let mut s = String::new();
        loop {
            let next = self.fetch()?;
            if next.text == "EOF" {
                break;
            }
            s.push_str(&next.text);
            self.consume();
        }
        self.consume(); // consume EOF

        let mut result = arg_token;
        result.text = s;
        Ok(Some(result))
    }

    fn parse_regex_group(&mut self, mode_name: &str) -> ParseResult<Token> {
        let first_token = self.fetch()?;
        let mut last_token = first_token.clone();
        let mut s = String::new();

        loop {
            let next = self.fetch()?;
            if next.text == "EOF" {
                break;
            }
            let candidate = format!("{}{}", s, next.text);
            if size_prefix(&candidate) {
                last_token = next;
                s = candidate;
                self.consume();
            } else {
                break;
            }
        }

        if s.is_empty() {
            return Err(ParseError::new(
                format!("Invalid {}: '{}'", mode_name, first_token.text),
                Some(&first_token),
            ));
        }

        Ok(first_token.range(&last_token, s))
    }

    /// Parse an argument group (with optional mode switch).
    pub fn parse_argument_group(
        &mut self,
        optional: bool,
        mode: Option<Mode>,
    ) -> ParseResult<Option<ParseNode>> {
        let arg_token = self.gullet.scan_argument(optional)?;
        let arg_token = match arg_token {
            Some(t) => t,
            None => return Ok(None),
        };

        let outer_mode = self.mode;
        if let Some(m) = mode {
            self.switch_mode(m);
        }

        let result: ParseResult<_> = (|| {
            let expression = self.parse_expression(false, Some("EOF"))?;
            self.expect("EOF", true)?;
            Ok(expression)
        })();
        let result_mode = self.mode;
        let expression = result;

        if mode.is_some() {
            self.switch_mode(outer_mode);
        }

        let expression = expression?;

        let result = ParseNode::OrdGroup {
            mode: result_mode,
            loc: Some(arg_token.loc.clone()),
            body: expression,
            semisimple: None,
        };

        Ok(Some(result))
    }
}

fn is_valid_unit(unit: &str) -> bool {
    matches!(
        unit,
        "pt" | "mm"
            | "cm"
            | "in"
            | "bp"
            | "pc"
            | "dd"
            | "cc"
            | "nd"
            | "nc"
            | "sp"
            | "px"
            | "ex"
            | "em"
            | "mu"
    )
}

// A bare dimension may end mid-number or mid-unit while tokens are read.
fn size_prefix(text: &str) -> bool {
    let text = text.trim();
    let number = text.strip_prefix(['+', '-']).unwrap_or(text).trim_start();
    if number.is_empty() {
        return true;
    }
    let rest = number.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest == number && !rest.starts_with('.') {
        return false;
    }
    let unit = rest
        .strip_prefix('.')
        .map_or(rest, |x| x.trim_start_matches(|c: char| c.is_ascii_digit()))
        .trim_start();
    unit.len() <= 2 && unit.bytes().all(|c| c.is_ascii_lowercase())
}

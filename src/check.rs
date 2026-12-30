//! Validate source tokens before expansion. Template-only operations stay private.
use std::{collections::HashSet, sync::LazyLock};

static COMMANDS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("commands.txt")
        .split_ascii_whitespace()
        .collect()
});

pub(crate) fn check(latex: &str) -> Result<(), String> {
    let mut lexer = crate::Lexer::new(latex);
    let mut envs = Vec::new();
    loop {
        let token = lexer.next_span();
        if token.is_eof {
            break;
        }
        let Some(command) = token.text.strip_prefix('\\') else {
            continue;
        };
        match command {
            "begin" | "end" if COMMANDS.contains(command) => {
                let Some((name, _)) = latex[token.loc.end..]
                    .trim_start()
                    .strip_prefix('{')
                    .and_then(|s| s.split_once('}'))
                else {
                    return Err(format!("Expected an environment name after `\\{command}`"));
                };
                if !crate::environments::ENVIRONMENTS.contains_key(name) {
                    return Err(format!("`{name}` environment is not supported in formulas"));
                }
                if command == "begin" {
                    envs.push(name);
                } else if envs.pop() != Some(name) {
                    return Err(format!("Mismatched formula environment `{name}`"));
                }
            }
            "\\" if !envs.is_empty() => {}
            "cr" | "\\" => {
                return Err("Formulas cannot contain line breaks here; use `\\\\` inside a matrix, `cases` or `aligned`".into());
            }
            " " | "!" | "," | ":" | ";" | ">" | "#" | "$" | "%" | "&" | "_" | "{" | "}" | "|" => {}
            name if COMMANDS.contains(name) => {}
            _ => {
                return Err(format!(
                    "Undefined control sequence at position {}: `{}` is not allowed in a formula",
                    token.loc.start, token.text
                ));
            }
        }
    }
    if let Some(name) = envs.last() {
        return Err(format!("Unclosed formula environment `{name}`"));
    }
    Ok(())
}

#[test]
fn public_names_resolve_to_math_operations() {
    for name in COMMANDS.iter() {
        let word = format!("\\{name}");
        assert!(
            crate::functions::FUNCTIONS.contains_key(word.as_str())
                || crate::macro_expander::BUILTINS.contains_key(word.as_str())
                || crate::symbols::get_math_symbol(&word).is_some()
                || matches!(*name, "limits" | "nolimits"),
            "{word}"
        );
    }
}

#[test]
fn substack_uses_a_single_internal_column() {
    crate::parse(r"\sum_{\substack{i}}").unwrap();
    crate::parse(r"\begin{matrix}\substack{x\\y}\end{matrix}").unwrap();
    assert!(crate::parse(r"\substack{x&y}").is_err());
    assert!(crate::parse(r"\begin{subarray}{c}x\end{subarray}").is_err());
}

#[test]
fn every_public_command_parses_in_context() {
    use crate::{
        functions::FUNCTIONS,
        macro_expander::{BUILTINS, MacroDefinition},
    };
    let mut failures = Vec::new();
    for &name in COMMANDS.iter() {
        let command = format!(r"\{name}");
        let input = match name {
            "begin" | "end" => r"\begin{matrix}x\end{matrix}".into(),
            "hline" | "hdashline" => format!(r"\begin{{matrix}}{command} x\end{{matrix}}"),
            "limits" | "nolimits" => format!(r"\sum{command}_i"),
            "left" | "right" | "middle" => r"\left(x\middle|y\right)".into(),
            "genfrac" => r"\genfrac{}{}{}{}{x}{y}".into(),
            "above" => r"x\above 1pt y".into(),
            "operatorname" => r"\operatorname{rank}".into(),
            "Set" | "Braket" | "set" => format!("{command}{{x|y}}"),
            _ => match (
                FUNCTIONS.get(command.as_str()),
                BUILTINS.get(command.as_str()),
            ) {
                (_, Some(MacroDefinition::Text(t))) => format!(
                    "{command}{}",
                    "{x}".repeat(if t.contains("#2") {
                        2
                    } else {
                        usize::from(t.contains("#1"))
                    })
                ),
                (Some(spec), _) if spec.infix => format!("x{command} y"),
                (Some(spec), _) if spec.node_type == "delimsizing" => format!("{command}("),
                (Some(spec), _) => format!("{command}{}", "{x}".repeat(spec.num_args)),
                _ => command,
            },
        };
        match crate::parse(&input) {
            Ok(nodes) if !nodes.is_empty() => (),
            result => failures.push((input, result)),
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

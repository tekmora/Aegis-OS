// SPDX-FileCopyrightText: 2026 Lusoris <lusoris@proton.me>
// SPDX-License-Identifier: EUPL-1.2

//! Bounded macro-name recovery for the shared public-surface scanner.

use std::collections::{BTreeMap, BTreeSet};

/// Maximum bytes read from one source and tokens examined in one macro walk.
const TOKEN_BOUND: usize = 65_536;

/// Maximum qualifier and keyword tokens read between a visibility and its name.
const QUALIFIER_BOUND: usize = 8;

/// One matcher atom, with a single supported level of repetition.
enum Atom {
    Literal(String),
    Binding(String, String),
    Repeat(Vec<Atom>, Option<String>, usize, usize),
}

/// A metavariable which introduces public surface in a transcriber.
struct Generated {
    variable: String,
    /// The `$vis` metavariable in front of the item, or `None` for a literal `pub`.
    visibility: Option<String>,
    prefix: String,
    /// The matcher spells the same declaration, so the call itself carries it.
    spelled: bool,
}

/// A macro definition, its one supported arm and how its body reaches others.
struct Definition {
    name: String,
    file: String,
    matcher: Result<Vec<Atom>, String>,
    generated: Vec<Generated>,
    body: Vec<String>,
    nested: Nested,
}

/// What the macros called in a definition's body add to its public surface.
enum Nested {
    /// None of them introduces a public name.
    Silent,
    /// They repeat only declarations their own call spells out.
    Spelled,
    /// The named macro introduces a name its call does not spell.
    Opaque(String),
}

/// Tokenized source with ranges occupied by macro definitions.
struct Source {
    file: String,
    tokens: Vec<String>,
    definitions: Vec<(usize, usize)>,
}

/// Returns the matching close delimiter without using recursion.
fn group_end(tokens: &[String], start: usize) -> Result<usize, String> {
    let mut stack = Vec::new();
    for (offset, token) in tokens.iter().enumerate().skip(start).take(TOKEN_BOUND) {
        match token.as_str() {
            "(" => stack.push(")"),
            "[" => stack.push("]"),
            "{" => stack.push("}"),
            ")" | "]" | "}" => {
                if stack.pop() != Some(token.as_str()) {
                    return Err("unbalanced delimiter".into());
                }
                if stack.is_empty() {
                    return Ok(offset);
                }
            }
            _ => {}
        }
    }
    Err("unclosed delimiter or token bound exceeded".into())
}

/// Returns whether a token is an ASCII Rust identifier.
fn is_ident(token: &str) -> bool {
    let mut chars = token.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Skips a quoted string or character literal, including escaped quotes.
fn quoted_end(bytes: &[u8], start: usize, quote: u8) -> Result<usize, String> {
    let mut escaped = false;
    for (at, byte) in bytes
        .iter()
        .enumerate()
        .skip(start.saturating_add(1))
        .take(TOKEN_BOUND)
    {
        if *byte == quote && !escaped {
            return Ok(at.saturating_add(1));
        }
        escaped = *byte == b'\\' && !escaped;
        if *byte != b'\\' {
            escaped = false;
        }
    }
    Err("unclosed quoted literal".into())
}

/// Skips a nested block comment.
fn block_comment_end(bytes: &[u8], start: usize) -> Result<usize, String> {
    let mut depth = 1usize;
    let mut at = start.saturating_add(2);
    for _ in 0..TOKEN_BOUND {
        if at.saturating_add(1) >= bytes.len() {
            break;
        }
        if bytes.get(at..at.saturating_add(2)) == Some(b"/*") {
            depth = depth.saturating_add(1);
            at = at.saturating_add(2);
        } else if bytes.get(at..at.saturating_add(2)) == Some(b"*/") {
            depth = depth.saturating_sub(1);
            at = at.saturating_add(2);
            if depth == 0 {
                return Ok(at);
            }
        } else {
            at = at.saturating_add(1);
        }
    }
    Err("unclosed block comment or byte bound exceeded".into())
}

/// Returns the end of the comment at `start`, or `None` when none begins there.
fn comment_end(body: &str, start: usize) -> Result<Option<usize>, String> {
    let tail = body.get(start..).unwrap_or("");
    if tail.starts_with("//") {
        let end = tail
            .find('\n')
            .map_or(body.len(), |n| start.saturating_add(n).saturating_add(1));
        return Ok(Some(end));
    }
    if tail.starts_with("/*") {
        return block_comment_end(body.as_bytes(), start).map(Some);
    }
    Ok(None)
}

/// Returns the attribute tokens the compiler hands a macro for a doc comment.
///
/// `#[$doc:meta]` binds a `///` line, so dropping it would refuse a valid call.
/// The text is left out, because no name depends on it.
fn doc_attribute(comment: &str) -> Vec<String> {
    let outer = (comment.starts_with("///") && !comment.starts_with("////"))
        || (comment.starts_with("/**") && !comment.starts_with("/***") && comment != "/**/");
    let inner = comment.starts_with("//!") || comment.starts_with("/*!");
    let tokens: &[&str] = match (outer, inner) {
        (true, _) => &["#", "[", "doc", "=", "\"\"", "]"],
        (_, true) => &["#", "!", "[", "doc", "=", "\"\"", "]"],
        _ => &[],
    };
    tokens.iter().map(ToString::to_string).collect()
}

/// Returns the end of a character literal, or `None` when the quote opens a lifetime.
fn character_end(body: &str, start: usize) -> Option<usize> {
    let inner = start.saturating_add(1);
    let first = body.get(inner..)?.chars().next()?;
    if first == '\\' {
        return quoted_end(body.as_bytes(), start, b'\'').ok();
    }
    let close = inner.saturating_add(first.len_utf8());
    (body.as_bytes().get(close) == Some(&b'\'')).then(|| close.saturating_add(1))
}

/// Reads a raw string, its byte and C forms included, when one begins at `start`.
fn raw_string_end(bytes: &[u8], start: usize) -> Option<usize> {
    let prefixed = matches!(bytes.get(start), Some(b'b' | b'c'));
    let start = start.saturating_add(usize::from(prefixed));
    if bytes.get(start) != Some(&b'r') {
        return None;
    }
    let mut hashes = 0usize;
    while hashes < 255 && bytes.get(start.saturating_add(hashes).saturating_add(1)) == Some(&b'#') {
        hashes = hashes.saturating_add(1);
    }
    if bytes.get(start.saturating_add(hashes).saturating_add(1)) != Some(&b'"') {
        return None;
    }
    let mut at = start.saturating_add(hashes).saturating_add(2);
    for _ in 0..TOKEN_BOUND {
        if at >= bytes.len() {
            break;
        }
        if bytes.get(at) == Some(&b'"')
            && bytes
                .get(at.saturating_add(1)..at.saturating_add(hashes).saturating_add(1))
                .is_some_and(|tail| tail.iter().all(|byte| *byte == b'#'))
        {
            return Some(at.saturating_add(hashes).saturating_add(1));
        }
        at = at.saturating_add(1);
    }
    None
}

/// Lexes only the Rust token shapes needed to locate macros and bindings.
fn lex(body: &str) -> Result<Vec<String>, String> {
    let bytes = body.as_bytes();
    if bytes.len() > TOKEN_BOUND {
        return Err("source byte bound exceeded".into());
    }
    let mut out = Vec::new();
    let mut at = 0usize;
    for _ in 0..TOKEN_BOUND {
        if out.len() > TOKEN_BOUND {
            break;
        }
        if at >= bytes.len() {
            return Ok(out);
        }
        let byte = bytes.get(at).copied().unwrap_or_default();
        if byte.is_ascii_whitespace() {
            at = at.saturating_add(1);
            continue;
        }
        if let Some(end) = comment_end(body, at)? {
            out.extend(doc_attribute(body.get(at..end).unwrap_or("")));
            at = end;
            continue;
        }
        let end = if byte == b'"' {
            quoted_end(bytes, at, b'"')?
        } else if byte == b'\'' {
            character_end(body, at).unwrap_or(at.saturating_add(1))
        } else if let Some(end) = raw_string_end(bytes, at) {
            end
        } else if byte.is_ascii_alphanumeric() || byte == b'_' {
            let mut end = at.saturating_add(1);
            while end < bytes.len()
                && bytes
                    .get(end)
                    .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            {
                end = end.saturating_add(1);
            }
            end
        } else {
            at.saturating_add(1)
        };
        out.push(body.get(at..end).unwrap_or("").to_string());
        at = end;
    }
    Err("source token bound exceeded".into())
}

/// Returns the visibility variable when `tokens` opens with `pub` or an item behind `$vis`.
fn visibility(tokens: &[String]) -> Option<(Option<String>, usize)> {
    match tokens {
        [public, ..] if public == "pub" => Some((None, 1)),
        [dollar, name, ..] if dollar == "$" && is_ident(name) => Some((Some(name.clone()), 2)),
        _ => None,
    }
}

/// Finds public item and field metavariables in one transcriber.
fn public_variables(tokens: &[String]) -> Vec<Generated> {
    let mut out = Vec::new();
    for at in 0..tokens.len().min(TOKEN_BOUND) {
        let Some((visibility, width)) = tokens.get(at..).and_then(visibility) else {
            continue;
        };
        let tail = tokens.get(at.saturating_add(width)..).unwrap_or(&[]);
        let (prefix, offset) = item_prefix(tail);
        let [dollar, variable, rest @ ..] = tail.get(offset..).unwrap_or(&[]) else {
            continue;
        };
        let field = offset == 0;
        if dollar != "$"
            || !is_ident(variable)
            || (field && rest.first().map(String::as_str) != Some(":"))
        {
            continue;
        }
        out.push(Generated {
            variable: variable.clone(),
            visibility,
            prefix: prefix.to_string(),
            spelled: false,
        });
    }
    out
}

/// Returns the keyword the name readers know and the offset of the declared name.
///
/// Qualifiers never change the name, so `async fn`, `unsafe trait` and
/// `static mut` read as the plain item, and a `union` reads as a `struct`.
fn item_prefix(tail: &[String]) -> (&'static str, usize) {
    let mut constant = None;
    for (at, token) in tail.iter().enumerate().take(QUALIFIER_BOUND) {
        let next = at.saturating_add(1);
        let prefix = match token.as_str() {
            "struct" | "union" => "struct ",
            "enum" => "enum ",
            "trait" => "trait ",
            "type" => "type ",
            "fn" => "fn ",
            "static" => {
                let mutable = tail.get(next).is_some_and(|token| token == "mut");
                return ("static ", next.saturating_add(usize::from(mutable)));
            }
            "const" => {
                constant = Some(next);
                continue;
            }
            "unsafe" | "async" | "extern" | "safe" | "auto" => continue,
            literal if literal.starts_with('"') => continue,
            _ => break,
        };
        return (prefix, next);
    }
    constant.map_or(("", 0), |next| ("const ", next))
}

/// Detects a second repetition level in a generating transcriber.
fn nested_repetition(tokens: &[String]) -> Result<bool, String> {
    let mut closes = Vec::new();
    for at in 0..tokens.len().min(TOKEN_BOUND) {
        if closes.last().is_some_and(|end| at > *end) {
            closes.pop();
        }
        if tokens.get(at).map(String::as_str) != Some("$")
            || tokens.get(at.saturating_add(1)).map(String::as_str) != Some("(")
        {
            continue;
        }
        if !closes.is_empty() {
            return Ok(true);
        }
        closes.push(group_end(tokens, at.saturating_add(1))?);
    }
    Ok(false)
}

/// Parses a flat matcher fragment with no repetition.
fn flat_pattern(tokens: &[String]) -> Result<Vec<Atom>, String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    for _ in 0..TOKEN_BOUND {
        if at >= tokens.len() {
            return Ok(out);
        }
        if tokens.get(at).map(String::as_str) != Some("$") {
            if let Some(token) = tokens.get(at) {
                out.push(Atom::Literal(token.clone()));
            }
            at = at.saturating_add(1);
            continue;
        }
        if tokens.get(at.saturating_add(1)).map(String::as_str) == Some("(") {
            return Err("nested repetition is unsupported".into());
        }
        let (atom, next) = binding_atom(tokens, at)?;
        out.push(atom);
        at = next;
    }
    Err("matcher token bound exceeded".into())
}

/// Reads one named matcher binding.
fn binding_atom(tokens: &[String], at: usize) -> Result<(Atom, usize), String> {
    let (Some(name), Some(colon), Some(kind)) = (
        tokens.get(at.saturating_add(1)),
        tokens.get(at.saturating_add(2)),
        tokens.get(at.saturating_add(3)),
    ) else {
        return Err("incomplete metavariable".into());
    };
    if colon != ":" || !is_ident(name) {
        return Err("unsupported metavariable".into());
    }
    Ok((
        Atom::Binding(name.clone(), kind.clone()),
        at.saturating_add(4),
    ))
}

/// Parses matcher atoms with at most one level of repetition.
fn pattern(tokens: &[String]) -> Result<Vec<Atom>, String> {
    let mut out = Vec::new();
    let mut at = 0usize;
    for _ in 0..TOKEN_BOUND {
        if at >= tokens.len() {
            return Ok(out);
        }
        if tokens.get(at).map(String::as_str) != Some("$") {
            if let Some(token) = tokens.get(at) {
                out.push(Atom::Literal(token.clone()));
            }
            at = at.saturating_add(1);
            continue;
        }
        if tokens.get(at.saturating_add(1)).map(String::as_str) == Some("(") {
            let end = group_end(tokens, at.saturating_add(1))?;
            let inner = flat_pattern(
                tokens
                    .get(at.saturating_add(2)..end)
                    .ok_or("invalid repetition range")?,
            )?;
            let next = end.saturating_add(1);
            let (separator, marker) =
                if matches!(tokens.get(next).map(String::as_str), Some("*" | "+" | "?")) {
                    (None, next)
                } else {
                    (tokens.get(next).cloned(), next.saturating_add(1))
                };
            let (min, max) = match tokens.get(marker).map(String::as_str) {
                Some("*") => (0, TOKEN_BOUND),
                Some("+") => (1, TOKEN_BOUND),
                Some("?") => (0, 1),
                _ => return Err("unsupported repetition marker".into()),
            };
            out.push(Atom::Repeat(inner, separator, min, max));
            at = marker.saturating_add(1);
            continue;
        }
        let (atom, next) = binding_atom(tokens, at)?;
        out.push(atom);
        at = next;
    }
    Err("matcher token bound exceeded".into())
}

/// Returns whether `matcher` spells the declaration `generated` transcribes.
fn is_spelled(matcher: &[String], generated: &Generated) -> bool {
    let Some(vis) = generated.visibility.as_ref() else {
        return false;
    };
    (0..matcher.len().min(TOKEN_BOUND)).any(|at| {
        let tail = matcher.get(at..).unwrap_or(&[]);
        let [dollar, name, colon, kind, rest @ ..] = tail else {
            return false;
        };
        let (prefix, offset) = item_prefix(rest);
        dollar == "$"
            && name == vis
            && colon == ":"
            && kind == "vis"
            && offset > 0
            && prefix == generated.prefix
            && rest.get(offset.saturating_add(1)) == Some(&generated.variable)
    })
}

/// Keeps what can be public and marks each declaration the matcher spells.
fn surface(body: &[String], matcher: &[String], output: &[String]) -> Vec<Generated> {
    let is_visibility = |name: &String| {
        body.windows(4)
            .take(TOKEN_BOUND)
            .any(|w| matches!(w, [d, n, c, k] if d == "$" && n == name && c == ":" && k == "vis"))
    };
    let mut out = public_variables(output);
    out.retain(|found| found.visibility.as_ref().is_none_or(is_visibility));
    for found in &mut out {
        found.spelled = is_spelled(matcher, found);
    }
    out
}

/// Returns the names of the macros `body` calls.
fn called(body: &[String]) -> Vec<String> {
    body.windows(3)
        .take(TOKEN_BOUND)
        .filter_map(|window| match window {
            [name, bang, open]
                if is_ident(name) && bang == "!" && matches!(open.as_str(), "(" | "[" | "{") =>
            {
                Some(name.clone())
            }
            _ => None,
        })
        .collect()
}

/// Parses the single arm of a definition.
fn definition(name: String, file: String, body: &[String]) -> Definition {
    let parsed = (|| {
        if !matches!(body.first().map(String::as_str), Some("(" | "[" | "{")) {
            return Err("missing matcher group".into());
        }
        let end = group_end(body, 0)?;
        if body.get(end.saturating_add(1)).map(String::as_str) != Some("=")
            || body.get(end.saturating_add(2)).map(String::as_str) != Some(">")
        {
            return Err("missing macro arm separator".into());
        }
        let transcriber = end.saturating_add(3);
        let close = group_end(body, transcriber)?;
        let output = body
            .get(transcriber.saturating_add(1)..close)
            .ok_or("invalid transcriber range")?;
        if body
            .get(close.saturating_add(1)..)
            .is_some_and(|tail| tail.iter().any(|t| t != ";" && t != ","))
        {
            return Err("multiple or unsupported macro arms".into());
        }
        let matcher = body.get(1..end).ok_or("invalid matcher range")?;
        // A name the call spells out needs no expansion, so nesting refuses the
        // matcher only and leaves the spelled surface readable.
        let atoms = if nested_repetition(output)? {
            Err("nested repetition is unsupported".into())
        } else {
            pattern(matcher)
        };
        Ok((atoms, surface(body, matcher, output)))
    })();
    let (matcher, generated) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => (Err(error), surface(body, &[], body)),
    };
    Definition {
        name,
        file,
        matcher,
        generated,
        body: body.to_vec(),
        nested: Nested::Silent,
    }
}

/// Adds to `reach` every macro that calls a member of it, at any depth.
fn close_over_calls(calls: &[(String, Vec<String>)], reach: &mut BTreeSet<String>) {
    for _ in 0..calls.len() {
        let before = reach.len();
        for (name, called) in calls {
            if called.iter().any(|inner| reach.contains(inner)) {
                reach.insert(name.clone());
            }
        }
        if reach.len() == before {
            break;
        }
    }
}

/// Keeps the definitions whose call can add public surface.
///
/// A macro whose body calls a generating macro generates too, at any depth.
/// When the inner macro only repeats what its call spells out, the body or the
/// outer call carries the name and it is read there. Any other inner name is
/// not followed, so a call to the outer macro is refused.
fn generating(mut all: Vec<Definition>) -> Vec<Definition> {
    let names = |keep: fn(&Definition) -> bool| -> BTreeSet<String> {
        all.iter()
            .filter(|def| keep(def))
            .map(|def| def.name.clone())
            .collect()
    };
    let mut opaque = names(|def| def.generated.iter().any(|found| !found.spelled));
    let mut reach = names(|def| !def.generated.is_empty());
    let calls: Vec<(String, Vec<String>)> = all
        .iter()
        .map(|def| (def.name.clone(), called(&def.body)))
        .collect();
    close_over_calls(&calls, &mut opaque);
    close_over_calls(&calls, &mut reach);
    for (def, (_, called)) in all.iter_mut().zip(&calls) {
        if let Some(inner) = called.iter().find(|name| opaque.contains(*name)) {
            def.nested = Nested::Opaque(inner.clone());
        } else if called.iter().any(|name| reach.contains(name)) {
            def.nested = Nested::Spelled;
        }
    }
    all.retain(|def| !def.generated.is_empty() || !matches!(def.nested, Nested::Silent));
    all
}

/// Extracts definitions from one tokenized file and records their spans.
fn definitions(source: &mut Source) -> Result<Vec<Definition>, String> {
    let mut out = Vec::new();
    for at in 0..source.tokens.len().min(TOKEN_BOUND) {
        let t = &source.tokens;
        if t.get(at).map(String::as_str) != Some("macro_rules")
            || t.get(at.saturating_add(1)).map(String::as_str) != Some("!")
        {
            continue;
        }
        let Some(name) = t.get(at.saturating_add(2)) else {
            continue;
        };
        let open = at.saturating_add(3);
        let close = group_end(t, open)
            .map_err(|error| format!("macro {name} in {}: {error}", source.file))?;
        source.definitions.push((at, close));
        out.push(definition(
            name.clone(),
            source.file.clone(),
            t.get(open.saturating_add(1)..close)
                .ok_or("invalid macro body range")?,
        ));
    }
    Ok(out)
}

/// Matches one binding fragment and records its token when it is an identifier.
fn bind(kind: &str, input: &[String], at: usize) -> Result<Option<(usize, String)>, String> {
    let Some(token) = input.get(at) else {
        return Ok(None);
    };
    match kind {
        "ident" => Ok(is_ident(token).then(|| (at.saturating_add(1), token.clone()))),
        "literal" => Ok((token.starts_with('"')
            || token.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .then(|| (at.saturating_add(1), token.clone()))),
        "vis" => {
            let restricted = input.get(at.saturating_add(1)).is_some_and(|t| t == "(");
            Ok(Some(match (token.as_str(), restricted) {
                ("pub", true) => (
                    group_end(input, at.saturating_add(1))?.saturating_add(1),
                    "restricted".into(),
                ),
                ("pub", false) => (at.saturating_add(1), "pub".into()),
                _ => (at, String::new()),
            }))
        }
        "tt" => {
            let end = if matches!(token.as_str(), "(" | "[" | "{") {
                group_end(input, at)?.saturating_add(1)
            } else {
                at.saturating_add(1)
            };
            Ok(Some((end, token.clone())))
        }
        "meta" => {
            let end = input
                .iter()
                .enumerate()
                .skip(at)
                .take(TOKEN_BOUND)
                .find(|(_, t)| t.as_str() == "]")
                .map(|(i, _)| i);
            Ok(end.filter(|end| *end > at).map(|end| (end, token.clone())))
        }
        _ => Err(format!("unsupported fragment :{kind}")),
    }
}

/// Matches a flat atom sequence at `start`, retaining only complete bindings.
fn match_flat(
    atoms: &[Atom],
    input: &[String],
    start: usize,
    bindings: &mut BTreeMap<String, Vec<String>>,
) -> Result<Option<usize>, String> {
    let mut at = start;
    let saved = bindings.clone();
    for atom in atoms.iter().take(TOKEN_BOUND) {
        match atom {
            Atom::Literal(literal) if input.get(at) == Some(literal) => at = at.saturating_add(1),
            Atom::Literal(_) => {
                *bindings = saved;
                return Ok(None);
            }
            Atom::Binding(name, kind) => {
                let Some((next, value)) = bind(kind, input, at)? else {
                    *bindings = saved;
                    return Ok(None);
                };
                bindings.entry(name.clone()).or_default().push(value);
                at = next;
            }
            Atom::Repeat(..) => return Err("nested repetition is unsupported".into()),
        }
    }
    Ok(Some(at))
}

/// Matches one repeated flat sequence, including an optional trailing separator.
fn match_repeat(
    inner: &[Atom],
    separator: Option<&str>,
    bounds: (usize, usize),
    input: &[String],
    start: usize,
    bindings: &mut BTreeMap<String, Vec<String>>,
) -> Result<Option<usize>, String> {
    let mut at = start;
    let mut count = 0usize;
    for _ in 0..bounds.1.min(TOKEN_BOUND) {
        let Some(next) = match_flat(inner, input, at, bindings)? else {
            break;
        };
        if next == at {
            return Err("empty repetition is unsupported".into());
        }
        count = count.saturating_add(1);
        at = next;
        if let Some(sep) = separator {
            if input.get(at).map(String::as_str) != Some(sep) {
                break;
            }
            at = at.saturating_add(1);
        }
    }
    Ok((count >= bounds.0).then_some(at))
}

/// Requires every generated binding to use the `ident` fragment.
fn generated_binding_is_ident(atoms: &[Atom], variable: &str) -> bool {
    atoms.iter().any(|atom| match atom {
        Atom::Binding(name, kind) => name == variable && kind == "ident",
        Atom::Repeat(inner, ..) => inner.iter().any(
            |atom| matches!(atom, Atom::Binding(name, kind) if name == variable && kind == "ident"),
        ),
        Atom::Literal(_) => false,
    })
}

/// Reads the public declarations a call spells out in its own input.
fn spelled_names(input: &[String], reader: fn(&str) -> Option<String>) -> Vec<String> {
    (0..input.len().min(TOKEN_BOUND))
        .filter_map(|at| {
            let [public, tail @ ..] = input.get(at..)? else {
                return None;
            };
            let (prefix, offset) = item_prefix(tail);
            if public != "pub" || offset == 0 {
                return None;
            }
            reader(&format!("pub {prefix}{}: u8", tail.get(offset)?))
        })
        .collect()
}

/// Matches a whole invocation and returns what each metavariable bound.
fn bind_all(atoms: &[Atom], input: &[String]) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut bindings = BTreeMap::new();
    let mut at = 0usize;
    for atom in atoms.iter().take(TOKEN_BOUND) {
        at = match atom {
            Atom::Repeat(inner, separator, minimum, maximum) => match_repeat(
                inner,
                separator.as_deref(),
                (*minimum, *maximum),
                input,
                at,
                &mut bindings,
            )?,
            _ => match_flat(std::slice::from_ref(atom), input, at, &mut bindings)?,
        }
        .ok_or_else(|| "invocation does not fit matcher".to_string())?;
    }
    if at != input.len() {
        return Err("invocation does not fit matcher".into());
    }
    Ok(bindings)
}

/// Returns the public names one generated declaration takes from `bindings`.
fn bound_names(
    generated: &Generated,
    atoms: &[Atom],
    bindings: &BTreeMap<String, Vec<String>>,
    reader: fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    let variable = &generated.variable;
    if !generated_binding_is_ident(atoms, variable) {
        return Err(format!("${variable} is not bound as :ident"));
    }
    let values = bindings.get(variable).map_or(&[][..], Vec::as_slice);
    let visible = generated
        .visibility
        .as_ref()
        .map(|name| bindings.get(name).map_or(&[][..], Vec::as_slice));
    if visible.is_some_and(|each| each.len() != 1 && each.len() != values.len()) {
        return Err(format!("${variable} and its visibility repeat differently"));
    }
    let mut out = Vec::new();
    for (at, value) in values.iter().enumerate().take(TOKEN_BOUND) {
        let public = visible.is_none_or(|each| {
            let own = if each.len() == 1 { 0 } else { at };
            each.get(own).is_some_and(|text| text == "pub")
        });
        if public {
            out.extend(reader(&format!("pub {}{value}: u8", generated.prefix)));
        }
    }
    Ok(out)
}

/// Resolves all generated identifiers from one invocation.
fn resolve(
    def: &Definition,
    input: &[String],
    reader: fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    let mut out = spelled_names(input, reader);
    match &def.nested {
        Nested::Silent => {}
        Nested::Spelled => out.extend(spelled_names(&def.body, reader)),
        Nested::Opaque(inner) => {
            return Err(format!("its body calls the generating macro {inner}"));
        }
    }
    if def.generated.iter().all(|found| found.spelled) {
        return Ok(out);
    }
    let atoms = def.matcher.as_ref().map_err(Clone::clone)?;
    let bindings = bind_all(atoms, input)?;
    for generated in def.generated.iter().filter(|found| !found.spelled) {
        out.extend(bound_names(generated, atoms, &bindings, reader)?);
    }
    Ok(out)
}

/// Finds calls to known generating macros outside their definitions.
fn invocations(
    source: &Source,
    definitions: &[Definition],
    reader: fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for at in 0..source.tokens.len().min(TOKEN_BOUND) {
        if source
            .definitions
            .iter()
            .any(|(start, end)| at >= *start && at <= *end)
        {
            continue;
        }
        let mut candidates = definitions
            .iter()
            .filter(|def| source.tokens.get(at) == Some(&def.name));
        let Some(def) = candidates.next() else {
            continue;
        };
        if source.tokens.get(at.saturating_add(1)).map(String::as_str) != Some("!") {
            continue;
        }
        let open = at.saturating_add(2);
        if !matches!(
            source.tokens.get(open).map(String::as_str),
            Some("(" | "[" | "{")
        ) {
            continue;
        }
        if candidates.next().is_some() {
            return Err(format!(
                "macro {} in {}: ambiguous definitions including {}",
                def.name, source.file, def.file
            ));
        }
        let close = group_end(&source.tokens, open)
            .map_err(|error| format!("macro {} in {}: {error}", def.name, source.file))?;
        let input = source
            .tokens
            .get(open.saturating_add(1)..close)
            .ok_or("invalid invocation range")?;
        let names = resolve(def, input, reader).map_err(|error| {
            format!(
                "macro {} in {} (defined in {}): {error}",
                def.name, source.file, def.file
            )
        })?;
        out.extend(names);
    }
    Ok(out)
}

/// Returns public names introduced by resolvable local macro invocations.
pub fn generated_names(
    sources: &[(String, String)],
    reader: fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    let mut lexed = Vec::new();
    let mut defs = Vec::new();
    for (file, body) in sources.iter().take(TOKEN_BOUND) {
        let tokens = lex(body).map_err(|error| format!("source {file}: {error}"))?;
        let mut source = Source {
            file: file.clone(),
            tokens,
            definitions: Vec::new(),
        };
        defs.extend(definitions(&mut source)?);
        lexed.push(source);
    }
    let defs = generating(defs);
    let mut out = Vec::new();
    for source in &lexed {
        out.extend(invocations(source, &defs, reader)?);
    }
    Ok(out)
}

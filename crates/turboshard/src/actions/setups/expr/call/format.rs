//! `format`: filling `{n}` placeholders.

use super::Value;

/// The `format` function.
pub(super) struct Format;

impl Format {
    /// `format`: `{n}` takes argument n, `{{` and `}}` are braces.
    pub(super) fn apply(
        pattern: &str,
        args: &[Value],
    ) -> Result<Value, String> {
        let mut out = String::new();
        let mut chars = pattern.chars().peekable();
        while let Some(ch) = chars.next() {
            match (ch, chars.peek().copied()) {
                ('{', Some('{')) | ('}', Some('}')) => {
                    out.push(ch);
                    chars.next();
                }
                ('{', _) => {
                    let digits: String = chars
                        .by_ref()
                        .take_while(|next| *next != '}')
                        .collect();
                    out.push_str(&Self::argument(&digits, args)?);
                }
                ('}', _) => return Err("a `}` with no `{`".to_owned()),
                _ => out.push(ch),
            }
        }
        Ok(Value::Text(out))
    }

    /// The argument a `{n}` names, as text.
    fn argument(digits: &str, args: &[Value]) -> Result<String, String> {
        let index: usize = digits
            .parse()
            .map_err(|_| format!("`{{{digits}}}` isn't an argument number"))?;
        args.get(index)
            .map(Value::render)
            .ok_or_else(|| format!("`{{{index}}}` has no argument"))
    }
}

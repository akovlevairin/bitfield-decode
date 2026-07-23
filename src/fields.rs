//! Parsing of the `--fields` mask specification.

/// A single named slice of the bitfield, ordered from least significant bit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub width: u32,
}

impl Field {
    pub fn new(name: &str, width: u32) -> Field {
        Field {
            name: name.to_string(),
            width,
        }
    }
}

/// Parse a spec such as `a,b,c:4,d`.
pub fn parse_spec(spec: &str) -> Result<Vec<Field>, String> {
    if spec.trim().is_empty() {
        return Err("field spec is empty".to_string());
    }
    let mut fields: Vec<Field> = Vec::new();
    for raw in spec.split(',') {
        let token = raw.trim();
        if token.is_empty() {
            return Err("field spec contains an empty entry".to_string());
        }
        let mut parts = token.split(':');
        let name = parts.next().unwrap_or("").trim();
        let width_text = parts.next();
        if parts.next().is_some() {
            return Err(format!("field `{token}` has more than one width"));
        }
        if !valid_name(name) {
            return Err(format!("invalid field name `{name}`"));
        }
        if fields.iter().any(|field| field.name == name) {
            return Err(format!("duplicate field name `{name}`"));
        }
        let width = match width_text {
            None => 1,
            Some(text) => parse_width(text.trim(), name)?,
        };
        fields.push(Field::new(name, width));
    }
    let total: u32 = fields.iter().map(|field| field.width).sum();
    if total > 64 {
        return Err(format!("field widths total {total} bits, maximum is 64"));
    }
    Ok(fields)
}

fn parse_width(text: &str, name: &str) -> Result<u32, String> {
    let width: u32 = text
        .parse()
        .map_err(|_| format!("field `{name}` has a non-numeric width `{text}`"))?;
    if width == 0 || width > 64 {
        return Err(format!("field `{name}` width must be between 1 and 64"));
    }
    Ok(width)
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .next()
            .map_or(false, |c| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_width_is_one() {
        let fields = parse_spec("a,b,c,d").expect("spec");
        assert_eq!(fields.len(), 4);
        assert!(fields.iter().all(|field| field.width == 1));
    }

    #[test]
    fn explicit_width_is_kept() {
        let fields = parse_spec("mode:3, flag:2").expect("spec");
        assert_eq!(fields[0], Field::new("mode", 3));
        assert_eq!(fields[1], Field::new("flag", 2));
    }

    #[test]
    fn rejects_duplicates() {
        assert!(parse_spec("a,a").is_err());
    }

    #[test]
    fn rejects_bad_names() {
        assert!(parse_spec("1a").is_err());
        assert!(parse_spec("a b").is_err());
        assert!(parse_spec("").is_err());
    }

    #[test]
    fn rejects_oversized_total() {
        let spec = vec!["x:64"; 2].join(",");
        assert!(parse_spec(&spec).is_err());
    }
}

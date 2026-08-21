//! Decoding of an unsigned integer into named bitfield slices.

use crate::fields::Field;

/// One decoded slice of the input value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub name: String,
    pub value: u64,
    pub width: u32,
    pub offset: u32,
}

/// Number of bits covered by the field list.
pub fn total_width(fields: &[Field]) -> u32 {
    fields.iter().map(|field| field.width).sum()
}

fn mask_for(width: u32) -> u64 {
    if width >= 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    }
}

/// Split `value` into fields ordered from the least significant bit.
pub fn decode(value: u64, fields: &[Field]) -> Result<Vec<Decoded>, String> {
    let total = total_width(fields);
    if total == 0 {
        return Err("field spec is empty".to_string());
    }
    if total < 64 && value >> total != 0 {
        return Err(format!("value {value} needs more than {total} bits"));
    }
    let mut decoded = Vec::with_capacity(fields.len());
    let mut offset = 0;
    for field in fields {
        decoded.push(Decoded {
            name: field.name.clone(),
            value: (value >> offset) & mask_for(field.width),
            width: field.width,
            offset,
        });
        offset += field.width;
    }
    Ok(decoded)
}

/// Parse a literal as decimal, `0x` hex or `0b` binary.
pub fn parse_value(text: &str) -> Result<u64, String> {
    let trimmed = text.trim();
    let (digits, radix) = if let Some(rest) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        (rest, 16)
    } else if let Some(rest) = trimmed
        .strip_prefix("0b")
        .or_else(|| trimmed.strip_prefix("0B"))
    {
        (rest, 2)
    } else {
        (trimmed, 10)
    };
    if digits.is_empty() {
        return Err(format!("`{trimmed}` has no digits"));
    }
    u64::from_str_radix(digits, radix)
        .map_err(|_| format!("`{trimmed}` is not a valid u64 literal"))
}

/// Render decoded fields as aligned `name = value` lines.
pub fn render_plain(decoded: &[Decoded]) -> String {
    let mut lines = Vec::with_capacity(decoded.len());
    for item in decoded {
        lines.push(format!(
            "{:<12} = {:>4}  (0x{:x})",
            item.name, item.value, item.value
        ));
    }
    lines.join("\n")
}

/// Render decoded fields as a JSON object with numeric values.
pub fn render_json(decoded: &[Decoded]) -> String {
    let body: Vec<String> = decoded
        .iter()
        .map(|item| format!("    \"{}\": {}", item.name, item.value))
        .collect();
    format!("{{\n{}\n}}", body.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::parse_spec;

    fn sample() -> Vec<Field> {
        parse_spec("a,b,c,d").expect("spec")
    }

    #[test]
    fn decodes_from_low_bit() {
        let decoded = decode(11, &sample()).expect("decode");
        let values: Vec<u64> = decoded.iter().map(|item| item.value).collect();
        assert_eq!(values, vec![1, 1, 0, 1]);
    }

    #[test]
    fn tracks_offsets_for_wide_fields() {
        let spec = parse_spec("lo:4,hi:4").expect("spec");
        let decoded = decode(0xAB, &spec).expect("decode");
        assert_eq!(decoded[0].offset, 0);
        assert_eq!(decoded[1].offset, 4);
        assert_eq!(decoded[1].value, 0xA);
    }

    #[test]
    fn rejects_values_above_total_width() {
        let spec = parse_spec("a,b").expect("spec");
        assert!(decode(4, &spec).is_err());
    }

    #[test]
    fn parses_prefixed_literals() {
        assert_eq!(parse_value("11").expect("dec"), 11);
        assert_eq!(parse_value("0b1011").expect("bin"), 11);
        assert_eq!(parse_value("0xFF").expect("hex"), 255);
        assert!(parse_value("0x").is_err());
    }

    #[test]
    fn json_output_contains_names() {
        let decoded = decode(3, &sample()).expect("decode");
        let text = render_json(&decoded);
        assert!(text.starts_with('{'));
        assert!(text.contains("\"a\": 1"));
    }
}

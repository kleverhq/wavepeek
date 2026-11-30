use std::fmt;

use serde::Serialize;

use crate::waveform::RawValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum ValueKind {
    Real,
    String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct FormattedValue {
    #[serde(rename = "value")]
    pub(crate) text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    value_kind: Option<ValueKind>,
}

impl FormattedValue {
    pub(crate) fn bits(width: u32, bits: &str) -> Self {
        Self {
            text: format_verilog_literal(width, bits),
            value_kind: None,
        }
    }
}

impl From<&RawValue> for FormattedValue {
    fn from(value: &RawValue) -> Self {
        let (text, value_kind) = match value {
            RawValue::Bits { width, bits } => return Self::bits(*width, bits),
            RawValue::Real(bits) => (format_real(f64::from_bits(*bits)), Some(ValueKind::Real)),
            RawValue::String(text) => (text.clone(), Some(ValueKind::String)),
        };
        Self { text, value_kind }
    }
}

impl fmt::Display for FormattedValue {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.value_kind == Some(ValueKind::String) {
            let quoted = serde_json::to_string(self.text.as_str()).map_err(|_| fmt::Error)?;
            output.write_str(&quoted)
        } else {
            output.write_str(&self.text)
        }
    }
}

fn format_real(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        }
        .to_owned();
    }
    format!("{value:?}")
}

/// Formats the waveform facade's normalized four-state bits.
pub(crate) fn format_verilog_literal(width: u32, bits: &str) -> String {
    debug_assert!(
        bits.bytes()
            .all(|byte| matches!(byte, b'0' | b'1' | b'x' | b'z'))
    );
    if width == 0 {
        return "0'h0".to_string();
    }

    let mut digits = String::with_capacity(bits.len().div_ceil(4));
    let first_group_len = {
        let rem = bits.len() % 4;
        if rem == 0 { 4 } else { rem }
    };

    let mut index = 0usize;
    while index < bits.len() {
        let chunk_len = if index == 0 { first_group_len } else { 4 };
        let chunk = &bits[index..(index + chunk_len)];
        digits.push(bits_chunk_to_hex_digit(chunk));
        index += chunk_len;
    }

    format!("{width}'h{digits}")
}

fn bits_chunk_to_hex_digit(chunk: &str) -> char {
    if chunk.chars().all(|ch| ch == 'z') {
        return 'z';
    }
    if chunk.chars().all(|ch| matches!(ch, '0' | '1')) {
        let mut value = 0u8;
        for ch in chunk.chars() {
            value = (value << 1)
                + match ch {
                    '0' => 0,
                    '1' => 1,
                    _ => unreachable!("binary chunk must contain only 0/1"),
                };
        }
        return char::from_digit(u32::from(value), 16).unwrap_or('x');
    }

    'x'
}

#[cfg(test)]
mod tests {
    use super::{bits_chunk_to_hex_digit, format_real, format_verilog_literal};

    #[test]
    fn finite_real_formatter_uses_short_round_trip_decimals() {
        assert_eq!(format_real(0.1), "0.1");
        for original in [f64::from_bits(1), f64::MAX, 1.2345678901234567] {
            assert_eq!(
                format_real(original).parse::<f64>().unwrap().to_bits(),
                original.to_bits()
            );
        }
    }

    #[test]
    fn verilog_literal_formatter_emits_lowercase_hex_and_unknowns() {
        assert_eq!(format_verilog_literal(0, ""), "0'h0");
        assert_eq!(format_verilog_literal(8, "00001111"), "8'h0f");
        assert_eq!(format_verilog_literal(1, "1"), "1'h1");
        assert_eq!(format_verilog_literal(4, "zzzz"), "4'hz");
        assert_eq!(format_verilog_literal(4, "10xz"), "4'hx");
    }

    #[test]
    fn nibble_conversion_prefers_binary_then_z_then_x() {
        assert_eq!(bits_chunk_to_hex_digit("1010"), 'a');
        assert_eq!(bits_chunk_to_hex_digit("zz"), 'z');
        assert_eq!(bits_chunk_to_hex_digit("z1"), 'x');
    }
}

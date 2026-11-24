//! Shared bounded probe helpers for the real host collectors.
//!
//! A probe carries four independent axes: execution status, data quality, normalized observation
//! code, and bounded raw evidence. Parsers only translate recognized native output; an unknown or
//! localized format yields `Unknown`, never a negative observation.

use crate::local_identity::{
    run_bounded_command, run_bounded_command_merged, stdout_text, CommandOutput,
};
use crate::reason_codes;
use aak_ports::{CancelToken, CapabilitySupport, DataQuality, ExecutionBudget, PortError};

pub(crate) struct Probe {
    pub(crate) support: CapabilitySupport,
    pub(crate) quality: DataQuality,
    pub(crate) observation_code: u32,
    pub(crate) raw: Vec<u8>,
}

impl Probe {
    pub(crate) fn unavailable(reason_code: u16) -> Self {
        Self {
            support: CapabilitySupport::Unavailable { reason_code },
            quality: DataQuality::Unknown,
            observation_code: 0,
            raw: Vec::new(),
        }
    }

    pub(crate) fn static_support(support: CapabilitySupport) -> Self {
        Self {
            support,
            quality: DataQuality::Unknown,
            observation_code: 0,
            raw: Vec::new(),
        }
    }

    pub(crate) fn unparsed(output: CommandOutput, support: CapabilitySupport) -> Self {
        Self {
            support,
            quality: DataQuality::Unknown,
            observation_code: 0,
            raw: output.stdout,
        }
    }

    pub(crate) fn observed(
        support: CapabilitySupport,
        quality: DataQuality,
        observation_code: u32,
        raw: Vec<u8>,
    ) -> Self {
        Self {
            support,
            quality,
            observation_code,
            raw,
        }
    }
}

pub(crate) fn run_probe(
    program: &str,
    args: &[&str],
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Option<CommandOutput>, PortError> {
    match run_bounded_command(program, args, budget, cancel) {
        Ok(output) => Ok(Some(output)),
        Err(PortError::CapabilityUnavailable(_)) => Ok(None),
        Err(other) => Err(other),
    }
}

pub(crate) fn run_probe_merged(
    program: &str,
    args: &[&str],
    budget: ExecutionBudget,
    cancel: &CancelToken,
) -> Result<Option<CommandOutput>, PortError> {
    match run_bounded_command_merged(program, args, budget, cancel) {
        Ok(output) => Ok(Some(output)),
        Err(PortError::CapabilityUnavailable(_)) => Ok(None),
        Err(other) => Err(other),
    }
}

pub(crate) fn interpret(
    output: CommandOutput,
    support: CapabilitySupport,
    quality: DataQuality,
    parser: impl Fn(&str) -> Option<bool>,
) -> Probe {
    if output.status_code != Some(0) {
        return Probe::unavailable(reason_codes::PROBE_EXEC_FAILED);
    }
    match parser(&stdout_text(&output)) {
        Some(compliant) => Probe::observed(support, quality, u32::from(compliant), output.stdout),
        None => Probe::unparsed(output, support),
    }
}

pub(crate) fn parse_true_false(text: &str) -> Option<bool> {
    let value = text.trim();
    if value.eq_ignore_ascii_case("true") {
        Some(true)
    } else if value.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// Parses `0`/`1` or `true`/`false` without assuming localized labels.
pub(crate) fn parse_boolish(text: &str) -> Option<bool> {
    match text.trim() {
        "0" => Some(false),
        "1" => Some(true),
        other => parse_true_false(other),
    }
}

/// Parses a Windows `reg query` `REG_DWORD` value (`0x1`) by exact value name.
pub(crate) fn parse_reg_dword(text: &str, value_name: &str) -> Option<u32> {
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() >= 3
            && fields[0].eq_ignore_ascii_case(value_name)
            && fields[1].eq_ignore_ascii_case("REG_DWORD")
        {
            let raw = fields[2].trim();
            let hex = raw
                .strip_prefix("0x")
                .or_else(|| raw.strip_prefix("0X"))
                .unwrap_or(raw);
            return u32::from_str_radix(hex, 16).ok();
        }
    }
    None
}

/// Appends a bounded line to raw evidence, returning `false` when the next line would exceed `max`.
pub(crate) fn push_line(raw: &mut Vec<u8>, line: &str, max: usize) -> bool {
    let needed = line.len().saturating_add(1);
    if raw.len().saturating_add(needed) > max {
        return false;
    }
    raw.extend_from_slice(line.as_bytes());
    raw.push(b'\n');
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_and_reg_parsers_are_strict_and_case_insensitive() {
        assert_eq!(parse_true_false(" TRUE\n"), Some(true));
        assert_eq!(parse_true_false("False"), Some(false));
        assert_eq!(parse_true_false("On"), None);
        assert_eq!(parse_boolish("0"), Some(false));
        assert_eq!(parse_boolish("1"), Some(true));
        assert_eq!(parse_boolish("yes"), None);

        let reg = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System\r\n    EnableLUA    REG_DWORD    0x1\r\n";
        assert_eq!(parse_reg_dword(reg, "EnableLUA"), Some(1));
        assert_eq!(parse_reg_dword(reg, "enablelua"), Some(1));
        assert_eq!(parse_reg_dword(reg, "Missing"), None);
        assert_eq!(parse_reg_dword("EnableLUA REG_SZ 1", "EnableLUA"), None);
        assert_eq!(
            parse_reg_dword("EnableLUA REG_DWORD 0xZZ", "EnableLUA"),
            None
        );
    }

    #[test]
    fn bounded_line_appender_never_silently_truncates() {
        let mut raw = Vec::new();
        assert!(push_line(&mut raw, "abc", 4));
        assert!(!push_line(&mut raw, "def", 4));
        assert_eq!(raw, b"abc\n");
    }
}

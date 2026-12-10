//! Validate SSH signer lines without retaining key material in diagnostics.

use base64ct::{Base64, Encoding};
use std::fmt;

/// A malformed signer line's error kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignerLineError {
    /// The line has no principal that can match.
    NoPrincipal,
    /// The line has invalid quoting or options.
    BadOptions,
    /// The declared key type is unsupported.
    UnknownKeyType,
    /// The key body is not strict Base64.
    BadBase64,
    /// A required wire field is missing or incomplete.
    Truncated,
    /// The key type stored in the blob differs from the declared type.
    TypeMismatch,
    /// A fixed-width key has a different length.
    BadKeyLength,
    /// Bytes remain after the expected key fields.
    TrailingBytes,
}

impl fmt::Display for SignerLineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoPrincipal => "no principal",
            Self::BadOptions => "bad options",
            Self::UnknownKeyType => "unknown key type",
            Self::BadBase64 => "key body is not valid Base64",
            Self::Truncated => "key blob is truncated",
            Self::TypeMismatch => "key blob type does not match the declared key type",
            Self::BadKeyLength => "key field has the wrong length",
            Self::TrailingBytes => "key blob has trailing bytes",
        })
    }
}

/// The line number and error kind of a malformed signer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIssue {
    /// The 1-based line number in the original file.
    pub line: usize,
    /// The error kind, without any input bytes.
    pub error: SignerLineError,
}

/// Valid key count and malformed lines in an allowed signers file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignersAudit {
    /// Number of structurally valid entries.
    pub valid_keys: usize,
    /// Malformed entries in file order.
    pub issues: Vec<LineIssue>,
}

/// Validate a single non-comment signer line.
pub fn parse_signer_line(line: &str) -> Result<(), SignerLineError> {
    let mut fields = line.split_ascii_whitespace();
    let principal = fields.next().ok_or(SignerLineError::NoPrincipal)?;
    if principal == "ssh-ed25519" {
        return Err(SignerLineError::NoPrincipal);
    }
    let declared = fields.next().ok_or(SignerLineError::NoPrincipal)?;
    let body = fields.next().ok_or(SignerLineError::NoPrincipal)?;
    if declared != "ssh-ed25519" {
        return Err(SignerLineError::UnknownKeyType);
    }
    let decoded = Base64::decode_vec(body).map_err(|_| SignerLineError::BadBase64)?;
    let mut wire = decoded.as_slice();
    if read_string(&mut wire)? != declared.as_bytes() {
        return Err(SignerLineError::TypeMismatch);
    }
    if read_string(&mut wire)?.len() != 32 {
        return Err(SignerLineError::BadKeyLength);
    }
    if !wire.is_empty() {
        return Err(SignerLineError::TrailingBytes);
    }
    Ok(())
}

fn read_string<'a>(wire: &mut &'a [u8]) -> Result<&'a [u8], SignerLineError> {
    let (length, remainder) = wire
        .split_first_chunk::<4>()
        .ok_or(SignerLineError::Truncated)?;
    let length =
        usize::try_from(u32::from_be_bytes(*length)).map_err(|_| SignerLineError::Truncated)?;
    let (field, remainder) = remainder
        .split_at_checked(length)
        .ok_or(SignerLineError::Truncated)?;
    *wire = remainder;
    Ok(field)
}

/// Validate all non-comment entries, preserving their original line numbers.
pub fn audit_allowed_signers(content: &str) -> SignersAudit {
    let mut result = SignersAudit {
        valid_keys: 0,
        issues: Vec::new(),
    };
    for (index, line) in content.lines().enumerate() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_signer_line(line) {
            Ok(()) => result.valid_keys += 1,
            Err(error) => result.issues.push(LineIssue {
                line: index + 1,
                error,
            }),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64ct::{Base64, Encoding};

    fn key_blob(key_type: &str, fields: &[&[u8]]) -> Vec<u8> {
        let mut blob = Vec::new();
        for field in std::iter::once(key_type.as_bytes()).chain(fields.iter().copied()) {
            blob.extend_from_slice(&u32::try_from(field.len()).unwrap().to_be_bytes());
            blob.extend_from_slice(field);
        }
        blob
    }

    fn signer(key_type: &str, blob: &[u8]) -> String {
        format!("a@x {key_type} {}", Base64::encode_string(blob))
    }

    #[test]
    fn test_parse_signer_line_ed25519_rows() {
        use SignerLineError::*;
        let valid = key_blob("ssh-ed25519", &[&[7; 32]]);
        let mut trailing = valid.clone();
        trailing.extend_from_slice(&[0; 5]);
        let rows = [
            ("valid", signer("ssh-ed25519", &valid), Ok(())),
            (
                "bad alphabet",
                "a@x ssh-ed25519 !!!!".to_owned(),
                Err(BadBase64),
            ),
            (
                "truncated",
                signer("ssh-ed25519", &valid[..valid.len() - 4]),
                Err(Truncated),
            ),
            (
                "mismatch",
                signer("ssh-ed25519", &key_blob("ssh-rsa", &[&[7; 32]])),
                Err(TypeMismatch),
            ),
            (
                "trailing",
                signer("ssh-ed25519", &trailing),
                Err(TrailingBytes),
            ),
            (
                "key length",
                signer("ssh-ed25519", &key_blob("ssh-ed25519", &[&[7; 31]])),
                Err(BadKeyLength),
            ),
            (
                "no principal",
                format!("ssh-ed25519 {}", Base64::encode_string(&valid)),
                Err(NoPrincipal),
            ),
        ];
        for (label, line, expected) in rows {
            assert_eq!(parse_signer_line(&line), expected, "{label}");
        }
    }

    #[test]
    fn test_audit_allowed_signers_numbers_lines() {
        let valid = key_blob("ssh-ed25519", &[&[7; 32]]);
        let text = format!(
            "  # comment\n\n{}\n{}",
            signer("ssh-ed25519", &valid),
            signer("ssh-ed25519", &valid[..valid.len() - 4]),
        );
        let result = audit_allowed_signers(&text);
        assert_eq!(result.valid_keys, 1);
        assert_eq!(
            result.issues,
            vec![LineIssue {
                line: 4,
                error: SignerLineError::Truncated
            }]
        );

        let result = audit_allowed_signers("  # comment\n\n");
        assert_eq!(result.valid_keys, 0);
        assert!(result.issues.is_empty());
    }
}

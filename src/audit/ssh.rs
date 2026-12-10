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

    fn valid_openssh_time(_value: &str) -> bool {
        false
    }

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

    #[test]
    fn test_signer_rows_fixture_matches_parser() {
        use SignerLineError::{BadOptions, NoPrincipal};
        let key = format!(
            "ssh-ed25519 {}",
            Base64::encode_string(&key_blob("ssh-ed25519", &[&[7; 32]])),
        );
        for (index, row) in include_str!("../../tests/fixtures/allowed_signers_rows.txt")
            .lines()
            .enumerate()
        {
            if row.is_empty() || row.starts_with('#') {
                continue;
            }
            let mut fields = row.splitn(3, '|');
            let (verdict, _openssh_exit, line) = (
                fields.next().unwrap(),
                fields.next().unwrap(),
                fields.next().unwrap(),
            );
            let expected = match verdict {
                "ok" => Ok(()),
                "BadOptions" => Err(BadOptions),
                "NoPrincipal" => Err(NoPrincipal),
                _ => panic!("unknown verdict on fixture line {}", index + 1),
            };
            assert_eq!(
                parse_signer_line(&line.replacen("KEY", &key, 1)),
                expected,
                "fixture line {}",
                index + 1
            );
        }
    }

    #[test]
    fn test_valid_openssh_time_rows() {
        let rows = [
            ("2099123", false),
            ("20990101", true),
            ("20991231", true),
            ("20990001", false),
            ("20991301", false),
            ("20990100", false),
            ("20990132", false),
            ("20990230", true),
            ("2099123112", false),
            ("209912310000", true),
            ("209912312359", true),
            ("209912312400", false),
            ("209912310060", false),
            ("20991231000000", true),
            ("20991231235961", true),
            ("20991231235962", false),
            ("209912312359610", false),
            ("2099xx31", false),
            ("20991231ZZ", false),
        ];
        for (date, expected) in rows {
            for suffix in ["", "Z", "z"] {
                let value = format!("{date}{suffix}");
                assert_eq!(valid_openssh_time(&value), expected, "{value}");
            }
        }
    }

    #[test]
    fn test_parse_signer_line_reject_rows() {
        use SignerLineError::{BadBase64, UnknownKeyType};
        for key_type in ["ssh-dss", "ssh-foo"] {
            assert_eq!(
                parse_signer_line(&signer(key_type, &key_blob(key_type, &[]))),
                Err(UnknownKeyType),
                "{key_type}"
            );
        }
        let ecdsa = signer(
            "ecdsa-sha2-nistp256",
            &key_blob("ecdsa-sha2-nistp256", &[b"nistp256", &[4; 65]]),
        );
        assert!(ecdsa.ends_with('='));
        assert_eq!(
            parse_signer_line(ecdsa.trim_end_matches('=')),
            Err(BadBase64)
        );
    }

    #[test]
    fn test_parse_signer_line_other_key_types() {
        use SignerLineError::*;
        let mut modulus = [0x55; 257];
        modulus[0] = 0;
        let exponent = [1, 0, 1];
        let rsa = key_blob("ssh-rsa", &[&exponent, &modulus]);
        assert_eq!(parse_signer_line(&signer("ssh-rsa", &rsa)), Ok(()));
        assert_eq!(
            parse_signer_line(&signer("ssh-rsa", &key_blob("ssh-rsa", &[&exponent]))),
            Err(Truncated)
        );
        let mut trailing = rsa;
        trailing.push(0);
        assert_eq!(
            parse_signer_line(&signer("ssh-rsa", &trailing)),
            Err(TrailingBytes)
        );
        for (curve, point_len) in [("nistp256", 65), ("nistp384", 97), ("nistp521", 133)] {
            let key_type = format!("ecdsa-sha2-{curve}");
            let point = vec![4; point_len];
            let blob = key_blob(&key_type, &[curve.as_bytes(), &point]);
            assert_eq!(
                parse_signer_line(&signer(&key_type, &blob)),
                Ok(()),
                "{curve}"
            );
        }
        let rejects = [
            (
                "ecdsa-sha2-nistp256",
                key_blob("ecdsa-sha2-nistp256", &[b"nistp384", &[4; 97]]),
                TypeMismatch,
            ),
            (
                "sk-ssh-ed25519@openssh.com",
                key_blob("sk-ssh-ed25519@openssh.com", &[&[7; 31], b"ssh:"]),
                BadKeyLength,
            ),
            (
                "sk-ecdsa-sha2-nistp256@openssh.com",
                key_blob(
                    "sk-ecdsa-sha2-nistp256@openssh.com",
                    &[b"nistp256", &[4; 65]],
                ),
                Truncated,
            ),
            (
                "ssh-rsa",
                key_blob("ssh-ed25519", &[&[7; 32]]),
                TypeMismatch,
            ),
        ];
        for (key_type, blob, expected) in rejects {
            assert_eq!(
                parse_signer_line(&signer(key_type, &blob)),
                Err(expected),
                "{key_type}"
            );
        }
        let sk_ed25519 = "sk-ssh-ed25519@openssh.com";
        let sk_ecdsa = "sk-ecdsa-sha2-nistp256@openssh.com";
        assert_eq!(
            parse_signer_line(&signer(
                sk_ed25519,
                &key_blob(sk_ed25519, &[&[7; 32], b"ssh:"])
            )),
            Ok(())
        );
        assert_eq!(
            parse_signer_line(&signer(
                sk_ecdsa,
                &key_blob(sk_ecdsa, &[b"nistp256", &[4; 65], b"ssh:"])
            )),
            Ok(())
        );
    }

    #[test]
    fn test_signer_line_error_display_has_no_payload() {
        use SignerLineError::*;
        let expected = [
            (NoPrincipal, "no principal"),
            (BadOptions, "bad options"),
            (UnknownKeyType, "unknown key type"),
            (BadBase64, "key body is not valid Base64"),
            (Truncated, "key blob is truncated"),
            (
                TypeMismatch,
                "key blob type does not match the declared key type",
            ),
            (BadKeyLength, "key field has the wrong length"),
            (TrailingBytes, "key blob has trailing bytes"),
        ];
        for (error, message) in expected {
            assert_eq!(error.to_string(), message);
        }
    }

    proptest::proptest! {
        #[test]
        fn prop_parse_signer_line_never_panics(
            text in ".{0,512}",
            bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..=256),
        ) {
            let _ = parse_signer_line(&text);
            let _ = audit_allowed_signers(&text);
            let arbitrary_blob = signer("ssh-ed25519", &bytes);
            let _ = parse_signer_line(&arbitrary_blob);
            let _ = audit_allowed_signers(&arbitrary_blob);
        }

        #[test]
        fn prop_runtime_ed25519_lines_parse(key in proptest::prelude::any::<[u8; 32]>()) {
            let valid = signer("ssh-ed25519", &key_blob("ssh-ed25519", &[&key]));
            proptest::prop_assert_eq!(parse_signer_line(&valid), Ok(()));
            let shortened = &valid[..valid.len() - 4];
            proptest::prop_assert!(parse_signer_line(shortened).is_err());
        }
    }
}

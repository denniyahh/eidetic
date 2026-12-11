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

const KEY_TYPES: [&str; 7] = [
    "ssh-ed25519",
    "ssh-rsa",
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

fn is_field_separator(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t')
}

fn split_unquoted(
    input: &[u8],
    is_separator: impl Fn(u8) -> bool,
    escape_quotes: bool,
) -> Result<(&[u8], Option<&[u8]>), SignerLineError> {
    let mut quoted = false;
    let mut previous = 0;
    for (index, byte) in input.iter().copied().enumerate() {
        if byte == b'"' && (!escape_quotes || previous != b'\\') {
            quoted = !quoted;
        } else if !quoted && is_separator(byte) {
            return Ok((&input[..index], Some(&input[index + 1..])));
        }
        previous = byte;
    }
    if quoted {
        return Err(SignerLineError::BadOptions);
    }
    Ok((input, None))
}

fn has_principal(field: &str) -> bool {
    let principals = field
        .strip_prefix('"')
        .and_then(|quoted| quoted.strip_suffix('"'))
        .unwrap_or(field);
    !KEY_TYPES.contains(&field)
        && !principals.contains('"')
        && principals.split(',').any(|item| !item.is_empty())
}

fn valid_openssh_time(value: &str) -> bool {
    let value = value.strip_suffix(['Z', 'z']).unwrap_or(value);
    if !matches!(value.len(), 8 | 12 | 14) || !value.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    [
        (4, "01", "12"),
        (6, "01", "31"),
        (8, "00", "23"),
        (10, "00", "59"),
        (12, "00", "61"),
    ]
    .into_iter()
    .all(|(start, min, max)| {
        value
            .get(start..start + 2)
            .is_none_or(|digits| (min..=max).contains(&digits))
    })
}

fn validate_option(option: &str) -> Result<(), SignerLineError> {
    use SignerLineError::BadOptions;
    if option.eq_ignore_ascii_case("cert-authority") {
        return Ok(());
    }
    let (keyword, quoted_value) = option.split_once('=').ok_or(BadOptions)?;
    let value = quoted_value.strip_prefix('"').ok_or(BadOptions)?;
    // Within an option, a quote after a backslash is literal.
    let closing_quote = value
        .bytes()
        .enumerate()
        .find(|&(index, byte)| byte == b'"' && !value.as_bytes()[..index].ends_with(b"\\"))
        .map(|(index, _)| index)
        .filter(|index| index + 1 == value.len())
        .ok_or(BadOptions)?;
    let value = &value[..closing_quote];
    let is_time =
        keyword.eq_ignore_ascii_case("valid-after") || keyword.eq_ignore_ascii_case("valid-before");
    if keyword.eq_ignore_ascii_case("namespaces") || (is_time && valid_openssh_time(value)) {
        Ok(())
    } else {
        Err(BadOptions)
    }
}

fn validate_options(mut field: &[u8]) -> Result<(), SignerLineError> {
    loop {
        let (option, rest) = split_unquoted(field, |byte| byte == b',', true)?;
        // OpenSSH skips an empty item before another comma but rejects a trailing comma.
        if !option.is_empty() || rest.is_none() {
            let option = std::str::from_utf8(option).map_err(|_| SignerLineError::BadOptions)?;
            validate_option(option)?;
        }
        let Some(rest) = rest else {
            return Ok(());
        };
        field = rest;
    }
}

fn signer_fields(input: &[u8]) -> impl Iterator<Item = &[u8]> {
    input
        .split(u8::is_ascii_whitespace)
        .filter(|field| !field.is_empty())
}

fn known_key_type(field: &[u8]) -> Option<&str> {
    let field = std::str::from_utf8(field).ok()?;
    KEY_TYPES.contains(&field).then_some(field)
}

/// Validate a principal list and the key's SSH wire structure.
///
/// The first field is the principal list. If the next field is a supported key
/// type, the field after it is the encoded key. Otherwise, the next field must
/// be options followed by the type and key. Bytes after the key are opaque.
pub fn parse_signer_line(line: &[u8]) -> Result<(), SignerLineError> {
    use SignerLineError::*;
    let line = line.trim_ascii_start();
    let (principals, rest) = split_unquoted(line, is_field_separator, false)?;
    let principals = std::str::from_utf8(principals).map_err(|_| NoPrincipal)?;
    if !has_principal(principals) {
        return Err(NoPrincipal);
    }
    let rest = rest.ok_or(NoPrincipal)?.trim_ascii_start();
    let mut fields = signer_fields(rest);
    let candidate = fields.next().ok_or(NoPrincipal)?;
    let declared = if let Some(declared) = known_key_type(candidate) {
        declared
    } else {
        let (options, key) = split_unquoted(rest, is_field_separator, true)?;
        fields = signer_fields(key.unwrap_or_default());
        let declared = fields
            .next()
            .and_then(known_key_type)
            .ok_or(UnknownKeyType)?;
        validate_options(options)?;
        declared
    };
    let body = fields.next().ok_or(Truncated)?;
    let body = std::str::from_utf8(body).map_err(|_| BadBase64)?;
    let decoded = Base64::decode_vec(body).map_err(|_| BadBase64)?;
    let mut wire = decoded.as_slice();
    if read_string(&mut wire)? != declared.as_bytes() {
        return Err(TypeMismatch);
    }
    match declared {
        "ssh-ed25519" => read_ed25519(&mut wire)?,
        "ssh-rsa" => {
            read_string(&mut wire)?;
            read_string(&mut wire)?;
        }
        "ecdsa-sha2-nistp256" => read_ecdsa(&mut wire, b"nistp256")?,
        "ecdsa-sha2-nistp384" => read_ecdsa(&mut wire, b"nistp384")?,
        "ecdsa-sha2-nistp521" => read_ecdsa(&mut wire, b"nistp521")?,
        "sk-ssh-ed25519@openssh.com" => {
            read_ed25519(&mut wire)?;
            read_string(&mut wire)?;
        }
        "sk-ecdsa-sha2-nistp256@openssh.com" => {
            read_ecdsa(&mut wire, b"nistp256")?;
            read_string(&mut wire)?;
        }
        _ => return Err(UnknownKeyType),
    }
    if !wire.is_empty() {
        return Err(TrailingBytes);
    }
    Ok(())
}

fn read_ed25519(wire: &mut &[u8]) -> Result<(), SignerLineError> {
    if read_string(wire)?.len() != 32 {
        return Err(SignerLineError::BadKeyLength);
    }
    Ok(())
}

fn read_ecdsa(wire: &mut &[u8], curve: &[u8]) -> Result<(), SignerLineError> {
    if read_string(wire)? != curve {
        return Err(SignerLineError::TypeMismatch);
    }
    read_string(wire)?;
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
pub fn audit_allowed_signers(content: &[u8]) -> SignersAudit {
    let mut result = SignersAudit {
        valid_keys: 0,
        issues: Vec::new(),
    };
    for (index, line) in content.split(|&byte| byte == b'\n').enumerate() {
        let line = line.trim_ascii_start();
        if line.is_empty() || line.starts_with(b"#") {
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
            assert_eq!(parse_signer_line(line.as_bytes()), expected, "{label}");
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
        let result = audit_allowed_signers(text.as_bytes());
        assert_eq!(result.valid_keys, 1);
        assert_eq!(
            result.issues,
            vec![LineIssue {
                line: 4,
                error: SignerLineError::Truncated
            }]
        );

        let result = audit_allowed_signers(b"  # comment\n\n");
        assert_eq!(result.valid_keys, 0);
        assert!(result.issues.is_empty());
    }

    #[test]
    fn test_signer_structure_requires_utf8_but_comments_are_opaque() {
        use SignerLineError::*;

        let body = Base64::encode_string(&key_blob("ssh-ed25519", &[&[7; 32]]));
        let mut comments = b"  # raw comment \xff\r\n\r\n".to_vec();
        let comment_only = audit_allowed_signers(&comments);
        assert_eq!(comment_only.valid_keys, 0);
        assert!(comment_only.issues.is_empty());

        let quoted = format!(r#""a b" namespaces="x, y\"z" ssh-ed25519 {body}"#);
        comments.extend_from_slice(quoted.as_bytes());
        comments.extend_from_slice(b" \xff\r\n");
        let report = audit_allowed_signers(&comments);
        assert_eq!(report.valid_keys, 1);
        assert!(report.issues.is_empty());

        let defects: &[(&[u8], SignerLineError)] = &[
            (b"a\xff@x ssh-ed25519 ", NoPrincipal),
            (b"a@x namespaces=\"x\xff\" ssh-ed25519 ", BadOptions),
            (b"a@x ssh-ed2551\xff ", UnknownKeyType),
            (b"a@x ssh-ed25519 \xff", BadBase64),
        ];
        for &(prefix, error) in defects {
            let mut line = prefix.to_vec();
            line.extend_from_slice(body.as_bytes());
            line.extend_from_slice(b" ignored comment \xff");
            assert_eq!(parse_signer_line(&line), Err(error));
        }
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
                parse_signer_line(line.replacen("KEY", &key, 1).as_bytes()),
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
                parse_signer_line(signer(key_type, &key_blob(key_type, &[])).as_bytes()),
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
            parse_signer_line(ecdsa.trim_end_matches('=').as_bytes()),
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
        assert_eq!(
            parse_signer_line(signer("ssh-rsa", &rsa).as_bytes()),
            Ok(())
        );
        assert_eq!(
            parse_signer_line(signer("ssh-rsa", &key_blob("ssh-rsa", &[&exponent])).as_bytes()),
            Err(Truncated)
        );
        let mut trailing = rsa;
        trailing.push(0);
        assert_eq!(
            parse_signer_line(signer("ssh-rsa", &trailing).as_bytes()),
            Err(TrailingBytes)
        );
        for (curve, point_len) in [("nistp256", 65), ("nistp384", 97), ("nistp521", 133)] {
            let key_type = format!("ecdsa-sha2-{curve}");
            let point = vec![4; point_len];
            let blob = key_blob(&key_type, &[curve.as_bytes(), &point]);
            assert_eq!(
                parse_signer_line(signer(&key_type, &blob).as_bytes()),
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
                parse_signer_line(signer(key_type, &blob).as_bytes()),
                Err(expected),
                "{key_type}"
            );
        }
        let sk_ed25519 = "sk-ssh-ed25519@openssh.com";
        let sk_ecdsa = "sk-ecdsa-sha2-nistp256@openssh.com";
        assert_eq!(
            parse_signer_line(
                signer(sk_ed25519, &key_blob(sk_ed25519, &[&[7; 32], b"ssh:"])).as_bytes()
            ),
            Ok(())
        );
        assert_eq!(
            parse_signer_line(
                signer(
                    sk_ecdsa,
                    &key_blob(sk_ecdsa, &[b"nistp256", &[4; 65], b"ssh:"])
                )
                .as_bytes()
            ),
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
            text in "(?s:.{0,512})",
            bytes in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..=256),
        ) {
            let _ = parse_signer_line(text.as_bytes());
            let _ = audit_allowed_signers(text.as_bytes());
            let _ = parse_signer_line(&bytes);
            let _ = audit_allowed_signers(&bytes);
            let arbitrary_blob = signer("ssh-ed25519", &bytes);
            let _ = parse_signer_line(arbitrary_blob.as_bytes());
            let _ = audit_allowed_signers(arbitrary_blob.as_bytes());
        }

        #[test]
        fn prop_runtime_ed25519_lines_parse(key in proptest::prelude::any::<[u8; 32]>()) {
            let valid = signer("ssh-ed25519", &key_blob("ssh-ed25519", &[&key]));
            proptest::prop_assert_eq!(parse_signer_line(valid.as_bytes()), Ok(()));
            let shortened = &valid[..valid.len() - 4];
            proptest::prop_assert!(parse_signer_line(shortened.as_bytes()).is_err());
        }
    }
}

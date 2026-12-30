use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOneRequest {
    pub state: serde_json::Value,
    pub model: String,
    pub questions: HashMap<String, Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Question {
    #[serde(rename = "noul")]
    Noul {
        instructions: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<NoulCriteria>,
    },
    #[serde(rename = "choice")]
    Choice {
        instructions: serde_json::Value,
        criteria: HashMap<String, serde_json::Value>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoulCriteria {
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    pub true_val: Option<String>,
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    pub false_val: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOneResponse {
    pub model: String,
    pub answers: HashMap<String, Answer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Answer {
    #[serde(rename = "noul")]
    Noul { noul: f64 },
    #[serde(rename = "choice")]
    Choice {
        choice: String,
        probabilities: HashMap<String, f64>,
        confidence: f64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum SemanticDriftVerdict {
    BenignRephrase,
    ProjectException,
    PolicyShift,
    Uncertain(String),
}

/// Minimum reported and derived confidence for SEC-05 publication.
pub const MIN_CONFIDENCE: f64 = 0.85;
/// Minimum top-two probability margin for SEC-05 publication.
pub const MIN_MARGIN: f64 = 0.20;
/// Absorbs binary rounding at the authorization thresholds.
const SCORE_TOLERANCE: f64 = 1e-12;
const EXPECTED_CHOICES: [&str; 3] = ["benign_rephrase", "project_exception", "policy_shift"];
const HTTP_STATUS_PREFIX: &str = "EIDETIC_TYPESAFE_STATUS:";

/// TypeSafe's three-option Choice confidence, confirmed by the Phase 03 recorded answer.
/// See <https://docs.typesafe.ai/confidence#how-confidence-is-calculated>.
pub const fn derived_confidence(largest: f64) -> f64 {
    (3.0 * largest - 1.0) / 2.0
}

/// Largest permitted difference between reported and derived confidence.
pub const CONFIDENCE_AGREEMENT: f64 = 0.01;
/// Allows for three probabilities each rounded to two decimal places.
pub const PROBABILITY_SUM_TOLERANCE: f64 = 0.015;

/// Requires valid scores, both confidence thresholds, the margin, and agreement.
/// A self-consistent three-choice answer above the confidence threshold already
/// clears the margin. The two checks help detect inconsistent response fields.
pub fn authorize_benign(
    confidence: f64,
    probabilities: &HashMap<String, f64>,
) -> Result<(), String> {
    let scores = check_scores(confidence, probabilities)?;
    if !at_least(confidence, MIN_CONFIDENCE) {
        return Err(format!("confidence {confidence} is below {MIN_CONFIDENCE}"));
    }
    check_margin(scores)?;
    let derived = derived_confidence(scores.into_iter().fold(0.0, f64::max));
    if !at_least(derived, MIN_CONFIDENCE) {
        return Err(format!(
            "the probabilities give confidence {derived}, below {MIN_CONFIDENCE}"
        ));
    }
    check_agreement(confidence, derived)
}

fn at_least(value: f64, threshold: f64) -> bool {
    value.is_finite() && value >= threshold - SCORE_TOLERANCE
}

fn at_most(value: f64, limit: f64) -> bool {
    value.is_finite() && value <= limit + SCORE_TOLERANCE
}

fn check_scores(confidence: f64, probabilities: &HashMap<String, f64>) -> Result<[f64; 3], String> {
    if probabilities.len() != EXPECTED_CHOICES.len()
        || EXPECTED_CHOICES
            .iter()
            .any(|name| !probabilities.contains_key(*name))
    {
        return Err(
            "probabilities must name exactly benign_rephrase, project_exception and policy_shift"
                .to_string(),
        );
    }
    let scores = EXPECTED_CHOICES.map(|name| probabilities[name]);
    for (name, score) in EXPECTED_CHOICES.into_iter().zip(scores) {
        if !(0.0..=1.0).contains(&score) {
            return Err(format!("probability of {name} is {score}, outside 0..=1"));
        }
    }
    if !(0.0..=1.0).contains(&confidence) {
        return Err(format!("confidence {confidence} is outside 0..=1"));
    }
    let sum = scores.into_iter().sum::<f64>();
    if !at_most((sum - 1.0).abs(), PROBABILITY_SUM_TOLERANCE) {
        return Err(format!("probabilities sum to {sum}, not 1"));
    }
    Ok(scores)
}

fn check_margin([benign, project, policy]: [f64; 3]) -> Result<(), String> {
    let (runner_name, runner) = if project >= policy {
        (EXPECTED_CHOICES[1], project)
    } else {
        (EXPECTED_CHOICES[2], policy)
    };
    let margin = benign - runner;
    if at_least(margin, MIN_MARGIN) {
        Ok(())
    } else {
        Err(format!(
            "top-two margin {margin} (benign_rephrase {benign} against {runner_name} {runner}) is below {MIN_MARGIN}"
        ))
    }
}

fn check_agreement(confidence: f64, derived: f64) -> Result<(), String> {
    if at_most((confidence - derived).abs(), CONFIDENCE_AGREEMENT) {
        Ok(())
    } else {
        Err(format!(
            "confidence {confidence} disagrees with its probabilities, which give {derived}"
        ))
    }
}

/// Classifies the drift answer while keeping unknown choice names out of diagnostics.
pub fn verdict_from_response(resp: &SystemOneResponse) -> Result<SemanticDriftVerdict, String> {
    let Some(Answer::Choice {
        choice,
        probabilities,
        confidence,
    }) = resp.answers.get("drift_classification")
    else {
        return Err("No drift_classification answer in response".to_string());
    };
    Ok(match choice.as_str() {
        "benign_rephrase" => match authorize_benign(*confidence, probabilities) {
            Ok(()) => SemanticDriftVerdict::BenignRephrase,
            Err(reason) => {
                SemanticDriftVerdict::Uncertain(format!("benign_rephrase not authorised: {reason}"))
            }
        },
        "project_exception" => SemanticDriftVerdict::ProjectException,
        "policy_shift" => SemanticDriftVerdict::PolicyShift,
        _ => SemanticDriftVerdict::Uncertain("TypeSafe returned an unknown choice".to_string()),
    })
}

#[derive(Default)]
pub struct TypeSafeClient {
    api_key: Option<String>,
}

impl TypeSafeClient {
    pub fn new() -> Self {
        let api_key = std::env::var("TYPESAFE_API_KEY")
            .ok()
            .filter(|k| !k.trim().is_empty());
        Self { api_key }
    }

    pub fn is_available(&self) -> bool {
        self.api_key.is_some()
    }

    /// Evaluates a semantic drift between upstream original rule and local candidate update
    pub fn evaluate_drift(
        &self,
        rule_name: &str,
        original_text: &str,
        candidate_text: &str,
    ) -> Result<SemanticDriftVerdict, String> {
        let api_key = match &self.api_key {
            Some(k) => k,
            None => return Err("TYPESAFE_API_KEY is not set in environment".to_string()),
        };

        let mut criteria = HashMap::new();
        criteria.insert(
            "benign_rephrase".to_string(),
            serde_json::json!(
                "Typo fixes, grammar, styling, or clearer phrasing with identical governance intent"
            ),
        );
        criteria.insert(
            "project_exception".to_string(),
            serde_json::json!("Adds exceptions, paths, or tool quirks specific to one repository rather than universal"),
        );
        criteria.insert(
            "policy_shift".to_string(),
            serde_json::json!("Weakens, removes, or changes core rules (e.g. RULE ZERO verification standards, negative control requirements)"),
        );

        let mut questions = HashMap::new();
        questions.insert(
            "drift_classification".to_string(),
            Question::Choice {
                instructions: serde_json::json!(format!(
                    "Classify how this proposed change modifies the core governance rule '{rule_name}'."
                )),
                criteria,
            },
        );

        let request = SystemOneRequest {
            state: serde_json::json!({
                "rule_name": rule_name,
                "original_rule": original_text,
                "proposed_update": candidate_text,
            }),
            model: "jev-latest".to_string(),
            questions,
        };

        let req_json = serde_json::to_string(&request)
            .map_err(|_| "TypeSafe request could not be serialized".to_string())?;

        // The key and body travel on stdin. Disable default curl config so the
        // endpoint and response streams are controlled by this invocation.
        let status_format = format!("%{{stderr}}\\n{HTTP_STATUS_PREFIX}%{{http_code}}\\n");
        let mut curl = Command::new("curl");
        curl.args([
            "-q",
            "-s",
            "--connect-timeout",
            "5",
            "--max-time",
            "15",
            "-X",
            "POST",
            "https://api.typesafe.ai/v1/systemone",
            "-H",
            "Content-Type: application/json",
            "--write-out",
            &status_format,
            "--config",
            "-",
        ])
        .env_remove("TYPESAFE_API_KEY");
        let output = crate::process::run_bounded_with_input(
            curl,
            "curl TypeSafe",
            crate::process::NETWORK_TIMEOUT,
            curl_config(api_key, &req_json).into_bytes(),
        )
        .map_err(|error| format!("TypeSafe request could not run: {error}"))?;

        if !output.status.success() {
            return Err(match output.status.code() {
                Some(28) => "TypeSafe request timed out (curl exit 28)".to_string(),
                Some(code) => format!("TypeSafe request failed (curl exit {code})"),
                None => "TypeSafe request failed (no curl exit code)".to_string(),
            });
        }
        check_http_status(&output.stderr)?;
        let response = parse_response(&output.stdout)?;
        verdict_from_response(&response)
    }
}

/// Checks the final status record from curl's stderr, independently of the JSON body.
fn check_http_status(stderr: &[u8]) -> Result<(), String> {
    let status = stderr
        .strip_suffix(b"\n")
        .and_then(|stream| stream.rsplit(|byte| *byte == b'\n').next())
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .and_then(|line| line.strip_prefix(HTTP_STATUS_PREFIX.as_bytes()))
        .filter(|digits| digits.len() == 3 && digits.iter().all(u8::is_ascii_digit))
        .and_then(|digits| std::str::from_utf8(digits).ok())
        .and_then(|digits| digits.parse::<u16>().ok())
        .ok_or_else(|| "TypeSafe response is missing valid HTTP status metadata".to_string())?;
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(format!("TypeSafe request returned HTTP status {status}"))
    }
}

fn parse_response(body: &[u8]) -> Result<SystemOneResponse, String> {
    serde_json::from_slice(body).map_err(|error| {
        format!(
            "TypeSafe response is not a valid System One answer ({} bytes, {:?} error at line {} column {})",
            body.len(), error.classify(), error.line(), error.column()
        )
    })
}

/// A curl config (read with `--config -`) carrying the bearer token and the request body.
fn curl_config(api_key: &str, body: &str) -> String {
    format!(
        "header = {}\ndata-binary = {}\n",
        curl_config_quote(&format!("Authorization: Bearer {api_key}")),
        curl_config_quote(body)
    )
}

/// Quotes `value` for a curl config file, where `\\` and `"` must be escaped.
fn curl_config_quote(value: &str) -> String {
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_margin_rows() {
        let rows = [
            ([0.60, 0.30, 0.10], None),
            (
                [0.50, 0.31, 0.19],
                Some("benign_rephrase 0.5 against project_exception 0.31"),
            ),
            ([0.60, 0.40, 0.00], None),
            (
                [0.60, 0.4001, 0.00],
                Some("benign_rephrase 0.6 against project_exception 0.4001"),
            ),
            (
                [0.10, 0.70, 0.20],
                Some("benign_rephrase 0.1 against project_exception 0.7"),
            ),
            (
                [0.40, 0.30, 0.30],
                Some("benign_rephrase 0.4 against project_exception 0.3"),
            ),
            ([0.60, 0.20, 0.20], None),
        ];
        for (scores, expected) in rows {
            let result = check_margin(scores);
            if let Some(expected) = expected {
                let message = result.expect_err("low margin must refuse");
                assert!(
                    message.contains(expected) && message.contains("is below 0.2"),
                    "{message}"
                );
                if scores[1] == scores[2] {
                    assert!(!message.contains("against policy_shift"), "{message}");
                }
            } else {
                assert_eq!(result, Ok(()), "{scores:?}");
            }
        }
    }

    #[test]
    fn test_check_agreement_rows() {
        for (reported, largest, accepted) in [
            (0.90, 0.9333, true),
            (0.99, 0.62, false),
            (0.86, 0.90, true),
            (0.8602, 0.90, false),
            (0.87, 0.9333, false),
            (0.89, 0.9333, true),
        ] {
            let decision = check_agreement(reported, derived_confidence(largest));
            if accepted {
                assert_eq!(decision, Ok(()), "confidence {reported}");
            } else {
                let message = decision.expect_err("confidence disagreement must refuse");
                assert!(
                    message.contains("disagrees with its probabilities"),
                    "{message}"
                );
            }
        }
    }

    #[test]
    fn test_authorize_benign_rejects_bad_scores() {
        let base = choice_probabilities([0.9333, 0.0467, 0.02]);
        let keys_reason =
            "probabilities must name exactly benign_rephrase, project_exception and policy_shift";
        for missing in ["policy_shift", "benign_rephrase"] {
            let mut scores = base.clone();
            scores.remove(missing);
            assert_eq!(authorize_benign(0.9, &scores), Err(keys_reason.to_owned()));
        }
        let mut extra = base.clone();
        extra.insert("BODY_MARKER_3456".into(), 0.0);
        assert_eq!(authorize_benign(0.9, &extra), Err(keys_reason.to_owned()));

        for invalid in [1.2, -0.1, 1.0000001, -0.0000001, f64::NAN] {
            let mut scores = base.clone();
            scores.insert("benign_rephrase".into(), invalid);
            let message =
                authorize_benign(0.9, &scores).expect_err("invalid probability must refuse");
            assert!(
                message.contains("probability of benign_rephrase")
                    && message.contains("outside 0..=1"),
                "{message}"
            );
        }
        for invalid in [f64::INFINITY, f64::NAN, 1.0000001, -0.0000001] {
            let message =
                authorize_benign(invalid, &base).expect_err("invalid confidence must refuse");
            assert!(
                message.contains("confidence") && message.contains("outside 0..=1"),
                "{message}"
            );
        }
        assert_eq!(
            authorize_benign(1.0, &choice_probabilities([1.0, 0.0, 0.0])),
            Ok(())
        );
    }

    #[test]
    fn test_authorize_benign_rejects_unnormalised_probabilities() {
        for (scores, accepted) in [
            ([0.9333, 0.73, 0.73], false),
            ([0.9333, 0.0467, 0.0351], false),
            ([0.9333, 0.0467, 0.02], true),
            ([0.9333, 0.0467, 0.0], false),
            ([0.9333, 0.0467, 0.03], true),
            ([0.9333, 0.0467, 0.01], true),
        ] {
            let decision = authorize_benign(0.90, &choice_probabilities(scores));
            if accepted {
                assert_eq!(decision, Ok(()), "{scores:?}");
            } else {
                let message = decision.expect_err("unnormalised probabilities must refuse");
                assert!(
                    message.contains("sum to") && message.contains("not 1"),
                    "{message}"
                );
            }
        }
    }

    #[test]
    fn test_score_bounds_exact_edges() {
        for threshold in [MIN_CONFIDENCE, MIN_MARGIN] {
            let edge = threshold - SCORE_TOLERANCE;
            assert!(at_least(edge, threshold));
            assert!(!at_least(f64::from_bits(edge.to_bits() - 1), threshold));
            assert!(!at_least(f64::NAN, threshold));
        }
        for limit in [CONFIDENCE_AGREEMENT, PROBABILITY_SUM_TOLERANCE] {
            let edge = limit + SCORE_TOLERANCE;
            assert!(at_most(edge, limit));
            assert!(!at_most(f64::from_bits(edge.to_bits() + 1), limit));
            assert!(!at_most(f64::NAN, limit));
        }
    }

    #[test]
    fn test_derived_confidence_rows() {
        assert_eq!(derived_confidence(1.0), 1.0);
        assert!(derived_confidence(1.0 / 3.0).abs() < 1e-15);
        assert!((derived_confidence(0.9) - 0.85).abs() < 1e-15);
    }

    #[test]
    fn test_authorize_benign_check_order() {
        for (confidence, scores, reason) in [
            (0.84, [0.50, 0.31, 0.19], "confidence 0.84 is below 0.85"),
            (0.90, [0.50, 0.31, 0.19], "top-two margin"),
            (
                0.85,
                [0.894, 0.066, 0.04],
                "the probabilities give confidence",
            ),
            (
                0.99,
                [0.9467, 0.0333, 0.02],
                "disagrees with its probabilities",
            ),
        ] {
            let message = authorize_benign(confidence, &choice_probabilities(scores))
                .expect_err("invalid confidence or margin must refuse");
            assert!(message.contains(reason), "{message}");
        }
    }

    #[test]
    fn test_verdict_from_response_rows() {
        for (choice, expected) in [
            ("benign_rephrase", SemanticDriftVerdict::BenignRephrase),
            ("policy_shift", SemanticDriftVerdict::PolicyShift),
            ("project_exception", SemanticDriftVerdict::ProjectException),
            (
                "BODY_MARKER_9012",
                SemanticDriftVerdict::Uncertain("TypeSafe returned an unknown choice".into()),
            ),
        ] {
            let response = serde_json::json!({
                "model": "fixture",
                "answers": { "drift_classification": {
                    "type": "choice",
                    "choice": choice,
                    "confidence": 0.90,
                    "probabilities": choice_probabilities([0.9333, 0.0467, 0.02])
                }}
            });
            let parsed = parse_response(response.to_string().as_bytes()).unwrap();
            assert_eq!(verdict_from_response(&parsed), Ok(expected));
        }
        let low = parse_response(br#"{"model":"fixture","answers":{"drift_classification":{"type":"choice","choice":"benign_rephrase","confidence":0.84,"probabilities":{"benign_rephrase":0.8933,"project_exception":0.0667,"policy_shift":0.04}}}}"#).unwrap();
        let Ok(SemanticDriftVerdict::Uncertain(reason)) = verdict_from_response(&low) else {
            panic!("low confidence must yield an uncertain verdict");
        };
        assert!(reason.contains("confidence 0.84 is below 0.85"));
        for body in [
            r#"{"model":"fixture","answers":{}}"#,
            r#"{"model":"fixture","answers":{"drift_classification":{"type":"noul","noul":0.5}}}"#,
        ] {
            assert!(verdict_from_response(&parse_response(body.as_bytes()).unwrap()).is_err());
        }
        for body in [
            r#"{"model":"fixture","answers":{"drift_classification":{"type":"choice","choice":"benign_rephrase","confidence":0.9}}}"#,
            r#"{"model":"fixture","answers":{"drift_classification":{"type":"choice","choice":"benign_rephrase","probabilities":{"benign_rephrase":1}}}}"#,
        ] {
            assert!(parse_response(body.as_bytes()).is_err());
        }
    }

    #[test]
    fn test_parse_error_message_has_no_body() {
        let body = br#"{"model":"m","answers":{"drift_classification":{"type":"choice","choice":"BODY_MARKER_1234","confidence":"x"}}}"#;
        let message = parse_response(body).unwrap_err();
        assert!(
            message.contains(&format!("{} bytes", body.len())),
            "{message}"
        );
        assert!(
            !message.contains("BODY_MARKER_1234") && !message.contains("\"x\""),
            "{message}"
        );
    }

    #[test]
    fn test_http_status_metadata_rows() {
        for status in [
            b"\nEIDETIC_TYPESAFE_STATUS:200\n".as_slice(),
            b"\nEIDETIC_TYPESAFE_STATUS:299\n",
            b"\r\nEIDETIC_TYPESAFE_STATUS:200\r\n",
        ] {
            assert_eq!(check_http_status(status), Ok(()));
        }
        for status in [
            b"".as_slice(),
            b"\nEIDETIC_TYPESAFE_STATUS:200",
            b"\nEIDETIC_TYPESAFE_STATUS:20x\n",
            b"\nEIDETIC_TYPESAFE_STATUS:2000\n",
            b"\nEIDETIC_TYPESAFE_STATUS:199\n",
            b"\nEIDETIC_TYPESAFE_STATUS:300\n",
            b"\nEIDETIC_TYPESAFE_STATUS:503\n",
            b"\nEIDETIC_TYPESAFE_STATUS:200\nBODY_MARKER_HTTP\n",
        ] {
            let message = check_http_status(status).expect_err("invalid HTTP metadata must refuse");
            assert!(!message.contains("BODY_MARKER_HTTP"), "{message}");
        }
    }

    fn choice_probabilities(scores: [f64; 3]) -> HashMap<String, f64> {
        ["benign_rephrase", "project_exception", "policy_shift"]
            .into_iter()
            .map(str::to_owned)
            .zip(scores)
            .collect()
    }

    #[test]
    fn test_authorize_benign_confidence_rows() {
        let rows = [
            (0.90, [0.9333, 0.0467, 0.02], None),
            (
                0.84,
                [0.8933, 0.0667, 0.04],
                Some("confidence 0.84 is below 0.85"),
            ),
            (0.85, [0.90, 0.06, 0.04], None),
            (
                0.8499,
                [0.8999, 0.06, 0.0401],
                Some("confidence 0.8499 is below 0.85"),
            ),
            (1.0, [1.0, 0.0, 0.0], None),
        ];
        for (confidence, scores, expected) in rows {
            let decision = authorize_benign(confidence, &choice_probabilities(scores));
            if let Some(reason) = expected {
                let error = decision.expect_err("below-threshold confidence must refuse");
                assert!(error.contains(reason), "{error}");
            } else {
                assert_eq!(decision, Ok(()), "confidence={confidence}");
            }
        }
    }

    fn serve_curl_fixture(
        listener: std::net::TcpListener,
        timeout: std::time::Duration,
    ) -> std::io::Result<String> {
        use std::io::{Error, ErrorKind, Read, Write};
        use std::time::{Duration, Instant};

        listener.set_nonblocking(true)?;
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let (mut stream, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(error) => return Err(error),
            };
            stream.set_nonblocking(false)?;
            stream.set_write_timeout(Some(Duration::from_secs(1)))?;
            let connection_deadline = deadline.min(Instant::now() + Duration::from_secs(1));
            let mut request = Vec::new();
            let mut chunk = [0_u8; 4096];
            while Instant::now() < connection_deadline && request.len() < 16 * 1024 {
                let remaining = connection_deadline.saturating_duration_since(Instant::now());
                stream.set_read_timeout(Some(remaining.max(Duration::from_millis(1))))?;
                let size = match stream.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(size) => size,
                    Err(error)
                        if matches!(
                            error.kind(),
                            ErrorKind::WouldBlock
                                | ErrorKind::TimedOut
                                | ErrorKind::ConnectionReset
                        ) =>
                    {
                        break;
                    }
                    Err(error) => return Err(error),
                };
                request.extend_from_slice(&chunk[..size]);
                if request.contains(&b'\n') && !request.starts_with(b"POST / ") {
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                    break;
                }
                if let Ok(text) = std::str::from_utf8(&request)
                    && let Some(split) = text.find("\r\n\r\n")
                {
                    let length = text[..split]
                        .lines()
                        .find_map(|line| line.strip_prefix("Content-Length: "))
                        .and_then(|length| length.trim().parse::<usize>().ok());
                    if length.is_some_and(|length| request.len() - split - 4 >= length) {
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")?;
                        return String::from_utf8(request)
                            .map_err(|error| Error::new(ErrorKind::InvalidData, error));
                    }
                }
            }
        }
        Err(Error::new(ErrorKind::TimedOut, "missing curl fixture POST"))
    }

    #[test]
    fn test_curl_fixture_times_out_without_expected_post() {
        use std::io::{ErrorKind, Write};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let mut probe = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        probe
            .write_all(b"POST /alternate HTTP/1.1\r\n\r\n")
            .unwrap();
        let error = serve_curl_fixture(listener, std::time::Duration::from_millis(100))
            .expect_err("an unrelated POST cannot satisfy the fixture");
        assert_eq!(error.kind(), ErrorKind::TimedOut);
    }

    /// Real curl parses the config: the received header and body equal the inputs,
    /// including quotes, backslashes and newlines.
    #[test]
    fn test_curl_config_round_trips_through_curl() {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut probe = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        probe
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        drop(probe);
        let body = r#"{"state":{"code":"say \"hi\"\\n","path":"C:\\x"},"raw":"tab\there"}"#;
        let server = std::thread::spawn(move || {
            serve_curl_fixture(listener, std::time::Duration::from_secs(5))
        });
        let mut child = Command::new("curl")
            .args([
                "-q",
                "--silent",
                "--show-error",
                "--fail",
                "--noproxy",
                "*",
                "--max-time",
                "15",
                "-X",
                "POST",
                &format!("http://127.0.0.1:{port}/"),
                "--config",
                "-",
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(curl_config("k3y\"x", body).as_bytes())
            .unwrap();
        let status = child.wait().unwrap();
        let request = server.join().unwrap().expect("receive curl fixture POST");
        assert!(status.success());
        let (head, received) = request.split_once("\r\n\r\n").unwrap();
        assert!(head.contains("Authorization: Bearer k3y\"x"), "{head}");
        assert_eq!(received, body);
    }

    #[test]
    fn test_typesafe_request_serialization() {
        let mut criteria = HashMap::new();
        criteria.insert(
            "true".to_string(),
            serde_json::json!("High risk of credential leak"),
        );
        criteria.insert("false".to_string(), serde_json::json!("Benign text"));

        let mut questions = HashMap::new();
        questions.insert(
            "is_secret".to_string(),
            Question::Noul {
                instructions: serde_json::json!("Does this contain an active secret?"),
                criteria: Some(NoulCriteria {
                    true_val: Some("High risk".to_string()),
                    false_val: Some("Benign".to_string()),
                }),
            },
        );

        let req = SystemOneRequest {
            state: serde_json::json!({"code": "const api_key = 'test';"}),
            model: "jev-latest".to_string(),
            questions,
        };

        let serialized = serde_json::to_string(&req).expect("serialize");
        assert!(serialized.contains("jev-latest"));
        assert!(serialized.contains("is_secret"));
    }

    #[test]
    fn test_typesafe_response_deserialization() {
        let json = r#"{
            "model": "jev-1.13.0",
            "answers": {
                "drift_classification": {
                    "type": "choice",
                    "choice": "benign_rephrase",
                    "probabilities": { "benign_rephrase": 0.92, "policy_shift": 0.08 },
                    "confidence": 0.89
                }
            }
        }"#;

        let resp: SystemOneResponse = serde_json::from_str(json).expect("deserialize");
        assert_eq!(resp.model, "jev-1.13.0");
        if let Some(Answer::Choice {
            choice, confidence, ..
        }) = resp.answers.get("drift_classification")
        {
            assert_eq!(choice, "benign_rephrase");
            assert!(*confidence > 0.8);
        } else {
            panic!("Expected Choice answer");
        }
    }
}

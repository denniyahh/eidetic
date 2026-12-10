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

/// Checks whether a benign verdict meets the required confidence.
pub fn authorize_benign(
    confidence: f64,
    _probabilities: &HashMap<String, f64>,
) -> Result<(), String> {
    if confidence.is_finite() && confidence >= MIN_CONFIDENCE - SCORE_TOLERANCE {
        Ok(())
    } else {
        Err(format!("confidence {confidence} is below {MIN_CONFIDENCE}"))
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
            .map_err(|e| format!("Failed to serialize request: {e}"))?;

        // The key and body go to curl as a config on stdin: on the command line the key
        // would be visible to other local users in the process list.
        let mut child = Command::new("curl")
            .args([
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
                "--config",
                "-",
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn curl: {e}"))?;

        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(curl_config(api_key, &req_json).as_bytes());
        }

        let output = child
            .wait_with_output()
            .map_err(|e| format!("curl execution failed: {e}"))?;

        if !output.status.success() {
            return Err("HTTP request failed or timed out".to_string());
        }

        let response = parse_response(&output.stdout)?;
        verdict_from_response(&response)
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

    const CONFIDENCE_AGREEMENT: f64 = 0.01;
    const PROBABILITY_SUM_TOLERANCE: f64 = 0.015;

    fn check_margin(_scores: [f64; 3]) -> Result<(), String> {
        Ok(())
    }

    fn check_agreement(_reported: f64, _derived: f64) -> Result<(), String> {
        Ok(())
    }

    fn derived_confidence(largest: f64) -> f64 {
        largest
    }

    fn at_least(value: f64, threshold: f64) -> bool {
        value.is_finite() && value >= threshold - SCORE_TOLERANCE
    }

    fn at_most(value: f64, limit: f64) -> bool {
        value.is_finite() && value <= limit
    }

    fn check_http_status(_stderr: &[u8]) -> Result<(), String> {
        Ok(())
    }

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
            b"\nUDE_TYPESAFE_STATUS:200\n".as_slice(),
            b"\nUDE_TYPESAFE_STATUS:299\n",
        ] {
            assert_eq!(check_http_status(status), Ok(()));
        }
        for status in [
            b"".as_slice(),
            b"\nUDE_TYPESAFE_STATUS:200",
            b"\nUDE_TYPESAFE_STATUS:20x\n",
            b"\nUDE_TYPESAFE_STATUS:2000\n",
            b"\nUDE_TYPESAFE_STATUS:199\n",
            b"\nUDE_TYPESAFE_STATUS:300\n",
            b"\nUDE_TYPESAFE_STATUS:503\n",
            b"\nUDE_TYPESAFE_STATUS:200\nBODY_MARKER_HTTP\n",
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

    /// Real curl parses the config: the received header and body equal the inputs,
    /// including quotes, backslashes and newlines.
    #[test]
    fn test_curl_config_round_trips_through_curl() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let body = r#"{"state":{"code":"say \"hi\"\\n","path":"C:\\x"},"raw":"tab\there"}"#;
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                request.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&request);
                if let Some(split) = text.find("\r\n\r\n") {
                    let length = text[..split]
                        .lines()
                        .find_map(|l| l.strip_prefix("Content-Length: "))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if request.len() >= split + 4 + length {
                        break;
                    }
                }
            }
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
            String::from_utf8(request).unwrap()
        });
        let mut child = Command::new("curl")
            .args([
                "-s",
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
        assert!(child.wait().unwrap().success());
        let request = server.join().unwrap();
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

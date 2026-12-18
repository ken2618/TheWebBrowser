use crate::cases::{CASES, Case};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

pub const PLATFORMS: [&str; 6] = ["linux", "macos", "windows", "freebsd", "ios", "android"];

pub fn revision() -> String {
    let result = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(result.status.success(), "cannot identify tested revision");
    String::from_utf8(result.stdout).unwrap().trim().to_string()
}

pub fn outcome(case: &Case, through: u8, result: std::thread::Result<Result<(), String>>) -> Value {
    let (status, detail) = match result {
        Ok(Ok(())) => ("pass", String::new()),
        Ok(Err(reason)) if case.pending && case.phase > through => ("pending", reason),
        Ok(Err(reason)) => ("fail", reason),
        Err(error) => (
            "error",
            error
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| error.downcast_ref::<&str>().map(|v| v.to_string()))
                .unwrap_or_else(|| "runner error".to_owned()),
        ),
    };
    json!({"id":case.name,"phase":case.phase,"status":status,"detail":detail})
}

fn complete(report: &Value, platform: &str, revision: &str) -> bool {
    if report["revision"] != revision
        || report["platform"] != platform
        || report["prerequisites"] != "pass"
    {
        return false;
    }
    let Some(rows) = report["cases"].as_array() else {
        return false;
    };
    rows.len() == CASES.len()
        && CASES.iter().all(|case| {
            rows.iter().any(|row| {
                row["id"] == case.name && row["phase"] == case.phase && row["status"] == "pass"
            })
        })
}

pub fn verify(dir: &Path, revision: &str) -> bool {
    let mut accepted = true;
    for platform in PLATFORMS {
        let file = dir.join(format!("{platform}.json"));
        let report = fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let valid = report.is_some_and(|r| complete(&r, platform, revision));
        println!("{platform}  {}", if valid { "PASS" } else { "INCOMPLETE" });
        accepted &= valid;
    }
    accepted
}

#[cfg(test)]
mod tests {
    use super::*;
    fn passing(platform: &str) -> Value {
        let rows = CASES
            .iter()
            .map(|c| outcome(c, 8, Ok(Ok(()))))
            .collect::<Vec<_>>();
        json!({"revision":"abc","platform":platform,"prerequisites":"pass","cases":rows})
    }

    #[test]
    fn strict_gate_rejects_missing_duplicate_skipped_or_stale_results() {
        let mut r = passing("linux");
        assert!(complete(&r, "linux", "abc"));
        assert!(!complete(&r, "android", "abc"));
        assert!(!complete(&r, "linux", "stale"));
        for bad in ["pending", "fail", "error", "ignored", "skipped", ""] {
            r["cases"][0]["status"] = json!(bad);
            assert!(!complete(&r, "linux", "abc"));
        }
        r["cases"][0] = r["cases"][1].clone();
        assert!(!complete(&r, "linux", "abc"));
        r["cases"].as_array_mut().unwrap().pop();
        assert!(!complete(&r, "linux", "abc"));
    }

    #[test]
    fn only_known_future_assertions_can_be_pending() {
        let future = CASES.iter().find(|c| c.pending).unwrap();
        let miss = || Ok(Err("unmet expectation".into()));
        assert_eq!(outcome(future, 1, miss())["status"], "pending");
        assert_eq!(outcome(future, future.phase, miss())["status"], "fail");
        assert_eq!(
            outcome(future, 1, Err(Box::new("timeout")))["status"],
            "error"
        );
        assert_eq!(outcome(&CASES[0], 1, miss())["status"], "fail");
    }

    #[test]
    fn all_six_platforms_are_required() {
        let dir = tempfile::tempdir().unwrap();
        for platform in PLATFORMS {
            assert!(!verify(dir.path(), "abc"));
            fs::write(
                dir.path().join(format!("{platform}.json")),
                passing(platform).to_string(),
            )
            .unwrap();
        }
        assert!(verify(dir.path(), "abc"));
        fs::write(dir.path().join("linux.json"), "invalid").unwrap();
        assert!(!verify(dir.path(), "abc"));
    }
}

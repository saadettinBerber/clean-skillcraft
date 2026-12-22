//! Report types and human/JSON formatters for `check-brief`.

use super::Role;
use serde::Serialize;
use std::io::{self, Write};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Finding {
    pub(crate) code: &'static str,
    pub(crate) line: Option<usize>,
    pub(crate) message: String,
}

impl Finding {
    pub(crate) fn new(code: &'static str, line: Option<usize>, message: impl Into<String>) -> Self {
        Self { code, line, message: message.into() }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Report {
    pub(crate) ok: bool,
    pub(crate) role: Role,
    pub(crate) source: String,
    pub(crate) findings: Vec<Finding>,
}

impl Report {
    pub(crate) fn new(role: Role, source: String, findings: Vec<Finding>) -> Self {
        let ok = findings.is_empty();
        Self { ok, role, source, findings }
    }

    pub(crate) fn write(&self, out: &mut impl Write, json: bool) -> io::Result<()> {
        if json {
            return self.write_json(out);
        }
        self.write_human(out)
    }

    fn write_json(&self, out: &mut impl Write) -> io::Result<()> {
        let payload = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        writeln!(out, "{payload}")
    }

    fn write_human(&self, out: &mut impl Write) -> io::Result<()> {
        let role = self.role.as_str();
        if self.ok {
            return writeln!(out, "OK ({role}): {}", self.source);
        }
        writeln!(
            out,
            "FAIL ({role}): {} ({} finding(s))",
            self.source,
            self.findings.len()
        )?;
        for finding in &self.findings {
            write_finding(out, &self.source, finding)?;
        }
        Ok(())
    }
}

fn write_finding(out: &mut impl Write, source: &str, finding: &Finding) -> io::Result<()> {
    match finding.line {
        Some(line) => writeln!(
            out,
            "{source}:{line}: [{}] {}",
            finding.code, finding.message
        ),
        None => writeln!(out, "{source}: [{}] {}", finding.code, finding.message),
    }
}

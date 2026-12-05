//! Plain text for a person (T160): what the MCP tools `warnings`, `improvement_plan` and `save_report` put in their
//! text block. It is built from the same JSON the tools return as `structuredContent`, so the numbers cannot differ;
//! the JSON itself stays the machine form. Short lines (at most [`WIDTH`] characters, wrapped at a space), headings
//! and plain words; no JSON.

use serde_json::Value;

/// The longest line, in characters; a word longer on its own (a path, a URL) gets a line of its own.
pub const WIDTH: usize = 100;

/// The text of a `warnings` answer: a heading with the time of the check, one block per fired rule, then one line
/// for the rules that did not fire and one for those that abstained.
pub fn warnings_text(body: &Value, workspace: Option<&str>, account: Option<&str>) -> String {
    let mut out = format!("Warnings, checked {}\n", time(str_of(body, "as_of_utc")));
    out += &scope_line(workspace, account);
    let hits = list(body, "hits");
    out += "\n";
    if hits.is_empty() {
        out += "No rule fired.\n";
    } else {
        let s = if hits.len() == 1 { "" } else { "s" };
        out += &format!("{} rule{s} fired.\n", hits.len());
        for (n, hit) in hits.iter().enumerate() {
            out += "\n";
            out += &block(n + 1, hit, "Steps:");
        }
        out += "\nThe other rules that were checked did not fire.\n";
    }
    let abstained = list(body, "abstained");
    if !abstained.is_empty() {
        let names: Vec<String> = abstained
            .iter()
            .map(|rule| {
                let title = str_of(rule, "title");
                match rule.get("reason").and_then(Value::as_str) {
                    Some(reason) if !reason.is_empty() => format!("{title} ({reason})"),
                    _ => title.to_string(),
                }
            })
            .collect();
        out += &format!("Not checked ({}): {}.\n", abstained.len(), names.join("; "));
    }
    wrap(&out, WIDTH)
}

/// The text of an `improvement_plan` answer: one heading per priority, one block per item ending with its fix.
pub fn plan_text(body: &Value, workspace: Option<&str>, account: Option<&str>) -> String {
    let mut out = "Improvement plan\n".to_string();
    out += &scope_line(workspace, account);
    let groups = list(body, "groups");
    if groups.is_empty() {
        out += "\nNothing to fix: no rule fired.\n";
    }
    for group in groups {
        out += &format!(
            "\nPriority {}\n",
            group.get("priority").unwrap_or(&Value::Null)
        );
        for (n, item) in list(group, "items").iter().enumerate() {
            out += "\n";
            out += &block(n + 1, item, "Fix:");
        }
    }
    wrap(&out, WIDTH)
}

/// The text of a `save_report` answer.
pub fn saved_text(id: i64, saved_utc: &str) -> String {
    format!("Report {id} saved at {}.\n", time(saved_utc))
}

/// `text` with every line longer than `width` characters wrapped at a space. A wrapped line goes on under the start of
/// its text: after its indent and its list mark (`- `, `1. `). A word longer than `width` gets a line of its own.
pub fn wrap(text: &str, width: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if line.chars().count() <= width {
            out.push(line.to_string());
            continue;
        }
        let indent = " ".repeat(hanging_indent(line));
        let lead = line.len() - line.trim_start().len();
        let mut current = line[..lead].to_string();
        let mut empty = true;
        for word in line[lead..].split(' ').filter(|w| !w.is_empty()) {
            let joined = current.chars().count() + 1 + word.chars().count();
            if !empty && joined > width {
                out.push(std::mem::replace(&mut current, indent.clone()));
                empty = true;
            }
            if !empty {
                current.push(' ');
            }
            current += word;
            empty = false;
        }
        out.push(current);
    }
    out.join("\n")
}

/// The width of a line's indent and list mark (`- `, `12. `): where its wrapped lines start.
fn hanging_indent(line: &str) -> usize {
    let rest = line.trim_start();
    let lead = line.len() - rest.len();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if rest.starts_with("- ") {
        lead + 2
    } else if digits > 0 && rest[digits..].starts_with(". ") {
        lead + digits + 2
    } else {
        lead
    }
}

/// One fired rule: its title, the measured line, why, the causes, then the steps under `steps_heading`. A line
/// whose value is missing is left out.
fn block(n: usize, hit: &Value, steps_heading: &str) -> String {
    let mut out = format!("{n}. {}\n", str_of(hit, "title"));
    for (label, key) in [("Measured", "summary"), ("Why", "why")] {
        if let Some(text) = hit
            .get(key)
            .and_then(Value::as_str)
            .filter(|t| !t.is_empty())
        {
            out += &format!("   {label}: {text}\n");
        }
    }
    let causes: Vec<&str> = list(hit, "causes")
        .iter()
        .filter_map(|c| c.get("text").and_then(Value::as_str))
        .collect();
    if !causes.is_empty() {
        out += "   Causes:\n";
        for cause in causes {
            out += &format!("   - {cause}\n");
        }
    }
    let steps: Vec<&str> = list(hit, "steps")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if !steps.is_empty() {
        out += &format!("   {steps_heading}\n");
        for (i, step) in steps.iter().enumerate() {
            out += &format!("   {}. {step}\n", i + 1);
        }
    } else if let Some(fix) = hit
        .get("fix")
        .and_then(Value::as_str)
        .filter(|f| !f.is_empty())
    {
        out += &format!("   Fix: {fix}\n");
    }
    out
}

/// `Scope: workspace a, account b` and a line break, or nothing when neither is given (an empty one counts as none).
fn scope_line(workspace: Option<&str>, account: Option<&str>) -> String {
    let parts: Vec<String> = [("workspace", workspace), ("account", account)]
        .into_iter()
        .filter_map(|(key, value)| {
            value
                .filter(|v| !v.is_empty())
                .map(|v| format!("{key} {v}"))
        })
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("Scope: {}\n", parts.join(", "))
    }
}

/// `2026-01-20T00:00:00+00:00` or `2026-01-20T00:00:00Z` as `2026-01-20 00:00 UTC`; any other text as it is.
fn time(utc: &str) -> String {
    let b = utc.as_bytes();
    let shaped = b.len() >= 16
        && b[10] == b'T'
        && b[13] == b':'
        && (utc.ends_with('Z') || utc.ends_with("+00:00"))
        && utc.is_char_boundary(16);
    if shaped {
        format!("{} {} UTC", &utc[..10], &utc[11..16])
    } else {
        utc.to_string()
    }
}

fn str_of<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn golden(dir: &str, name: &str) -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../parity")
            .join(dir)
            .join(format!("{name}.json"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// AC 4 and 5: no line over the width but a lone long word, and nothing of JSON.
    fn assert_readable(text: &str) {
        assert!(!text.is_empty());
        for line in text.lines() {
            let long = line.chars().count() > WIDTH;
            assert!(
                !long || !line.trim().contains(' '),
                "line over {WIDTH} characters: {line:?}"
            );
        }
        for bad in ["{", "\":", "\\n", "\"rule_id\""] {
            assert!(!text.contains(bad), "{bad:?} in {text}");
        }
    }

    #[test]
    fn warnings_of_the_default_golden_read_as_plain_text() {
        let text = warnings_text(&golden("golden", "mcp__warnings__all"), None, None);
        let want = "\
Warnings, checked 2026-01-20 00:00 UTC

1 rule fired.

1. Some Claude Code records are unreadable
   Measured: 25% of records from Claude Code 2.1.302 could not be read; target 2% or less, last 7
   days
   Why: Records the parser cannot read are left out of every number you see, so the totals are too
   low.
   Causes:
   - another-unknown-type records from Claude Code 2.1.302: 1 could not be read
   - future-record-type-xyz records from Claude Code 2.1.293: 1 could not be read
   - future-record-type-xyz records from Claude Code 2.1.295: 1 could not be read
   Steps:
   1. Most unreadable records are another-unknown-type records from Claude Code 2.1.302 (1 records).
   2. Update easy-personal to the latest version.
   3. If it stays high, tell the easy-personal maintainer about another-unknown-type records from
      Claude Code 2.1.302.

The other rules that were checked did not fire.
Not checked (5): Low cache reuse (less than 7 days of stored history); One project uses most of your
tokens (less than 7 days of stored history); Sessions grow too large (less than 7 days of stored
history); Token use jumped (less than 14 days of stored history); Many tool calls fail (no
kernel-trace tool calls in the window).
";
        assert_eq!(text, want);
        assert_readable(&text);
    }

    #[test]
    fn warnings_of_the_rich_golden_are_readable_and_name_every_hit() {
        let body = golden("golden-rich", "mcp__warnings__all");
        let text = warnings_text(&body, None, None);
        assert_readable(&text);
        for hit in body["hits"].as_array().unwrap() {
            assert!(text.contains(hit["title"].as_str().unwrap()), "{text}");
        }
        assert!(!text.contains("Not checked"), "no rule abstained: {text}");
    }

    #[test]
    fn no_hit_and_a_scope_and_an_abstained_rule_with_no_reason() {
        let body = json!({"as_of_utc": "2026-01-20T00:00:00+00:00", "hits": [],
            "abstained": [{"rule_id": "x", "title": "Token use jumped"}]});
        let text = warnings_text(&body, Some("acme"), Some("work"));
        assert_eq!(
            text,
            "Warnings, checked 2026-01-20 00:00 UTC\nScope: workspace acme, account work\n\n\
             No rule fired.\nNot checked (1): Token use jumped.\n"
        );
    }

    #[test]
    fn a_hit_with_no_steps_causes_or_why_leaves_those_lines_out() {
        let body = json!({"as_of_utc": "2026-01-20T00:00:00+00:00", "abstained": [],
            "hits": [{"title": "Low cache reuse", "summary": "19.3% of prompt tokens came from cache"}]});
        let text = warnings_text(&body, None, None);
        assert_eq!(
            text,
            "Warnings, checked 2026-01-20 00:00 UTC\n\n1 rule fired.\n\n1. Low cache reuse\n   \
             Measured: 19.3% of prompt tokens came from cache\n\nThe other rules that were checked did not fire.\n"
        );
    }

    #[test]
    fn the_plan_of_the_default_golden_reads_as_plain_text() {
        let text = plan_text(&golden("golden", "mcp__improvement_plan__all"), None, None);
        let want = "\
Improvement plan

Priority 2

1. Some Claude Code records are unreadable
   Measured: 25% of records from Claude Code 2.1.302 could not be read; target 2% or less, last 7
   days
   Why: Records the parser cannot read are left out of every number you see, so the totals are too
   low.
   Causes:
   - another-unknown-type records from Claude Code 2.1.302: 1 could not be read
   - future-record-type-xyz records from Claude Code 2.1.293: 1 could not be read
   - future-record-type-xyz records from Claude Code 2.1.295: 1 could not be read
   Fix:
   1. Most unreadable records are another-unknown-type records from Claude Code 2.1.302 (1 records).
   2. Update easy-personal to the latest version.
   3. If it stays high, tell the easy-personal maintainer about another-unknown-type records from
      Claude Code 2.1.302.
";
        assert_eq!(text, want);
        assert_readable(&text);
    }

    #[test]
    fn the_rich_plan_has_one_heading_per_priority_in_order() {
        let body = golden("golden-rich", "mcp__improvement_plan__all");
        let text = plan_text(&body, Some("acme"), None);
        assert_readable(&text);
        assert!(
            text.starts_with("Improvement plan\nScope: workspace acme\n\n"),
            "{text}"
        );
        let mut at = 0;
        for group in body["groups"].as_array().unwrap() {
            let heading = format!("\nPriority {}\n", group["priority"]);
            let found = text[at..].find(&heading).expect(&heading) + at;
            at = found + 1;
        }
    }

    #[test]
    fn a_plan_with_no_group_says_nothing_to_fix() {
        let text = plan_text(&json!({"groups": []}), None, None);
        assert_eq!(text, "Improvement plan\n\nNothing to fix: no rule fired.\n");
    }

    #[test]
    fn a_hit_with_only_a_fix_line_shows_it() {
        let body =
            json!({"groups": [{"priority": 1, "items": [{"title": "T", "fix": "Do this."}]}]});
        assert_eq!(
            plan_text(&body, None, None),
            "Improvement plan\n\nPriority 1\n\n1. T\n   Fix: Do this.\n"
        );
    }

    #[test]
    fn saved_is_one_plain_line() {
        assert_eq!(
            saved_text(12, "2026-12-06T14:03:22Z"),
            "Report 12 saved at 2026-12-06 14:03 UTC.\n"
        );
        // a time of another shape is shown as it is
        assert_eq!(saved_text(1, "later"), "Report 1 saved at later.\n");
    }

    #[test]
    fn wrap_breaks_at_a_space_keeps_the_indent_and_leaves_a_long_word_alone() {
        assert_eq!(wrap("aaa bbb ccc", 7), "aaa bbb\nccc");
        assert_eq!(wrap("  - aaa bbb ccc", 11), "  - aaa bbb\n    ccc");
        assert_eq!(wrap("  1. aaa bbb", 9), "  1. aaa\n     bbb");
        let word = "x".repeat(20);
        assert_eq!(wrap(&format!("a {word} b"), 10), format!("a\n{word}\nb"));
        // width counts characters, not bytes
        assert_eq!(wrap("ééé ééé", 7), "ééé ééé");
        assert_eq!(wrap("one\n\ntwo", 3), "one\n\ntwo");
    }
}

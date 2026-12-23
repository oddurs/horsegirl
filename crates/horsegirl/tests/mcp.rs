//! A scripted MCP client: it starts `horsegirl mcp`, speaks JSON-RPC on its
//! standard input and reads the answers from its standard output. Each tool
//! result is held to the shape in `docs/mcp.md`, and to the command line that
//! does the same work.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

fn horsegirl(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_horsegirl"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary runs");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input.as_bytes())
        .expect("the input is written");
    child.wait_with_output().expect("the binary ends")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The two eras of the protocol that the server serves.
#[derive(Clone, Copy, Debug)]
enum Era {
    /// `2025-11-25`: `initialize` opens a session, and a request carries no
    /// protocol state.
    Legacy,
    /// `2026-07-28`: `server/discover` opens, and every request carries the
    /// protocol version and the client capabilities in `_meta`.
    Modern,
}

/// The `_meta` that a `2026-07-28` client puts on each request.
fn modern_meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "scripted", "version": "0" }
    })
}

/// Sends a legacy `initialize`, then each request in `calls` with the ids 1,
/// 2 and so on, and closes standard input. Returns the answer to each request,
/// in the order of `calls`.
fn session(calls: &[Value]) -> Vec<Value> {
    session_in(Era::Legacy, calls)
}

/// As [`session`], but opens the session the way a client of `era` does.
fn session_in(era: Era, calls: &[Value]) -> Vec<Value> {
    let mut input = String::new();
    let mut push = |message: Value| {
        input.push_str(&message.to_string());
        input.push('\n');
    };
    match era {
        Era::Legacy => {
            push(json!({
                "jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": {
                    "protocolVersion": "2025-11-25",
                    "capabilities": {},
                    "clientInfo": { "name": "scripted", "version": "0" }
                }
            }));
            push(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        }
        Era::Modern => push(json!({
            "jsonrpc": "2.0", "id": 0, "method": "server/discover",
            "params": { "_meta": modern_meta() }
        })),
    }
    for (id, call) in (1..).zip(calls) {
        let mut request = json!({ "jsonrpc": "2.0", "id": id });
        let fields = call.as_object().expect("a call is an object");
        for (key, value) in fields {
            request[key] = value.clone();
        }
        if let Era::Modern = era {
            if request.get("params").is_none() {
                request["params"] = json!({});
            }
            request["params"]["_meta"] = modern_meta();
        }
        push(request);
    }
    let out = horsegirl(&["mcp"], &input);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let answers: Vec<Value> = text(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    let by_id = |id: usize| {
        let found = answers.iter().find(|answer| answer["id"] == json!(id));
        found
            .cloned()
            .unwrap_or_else(|| panic!("no answer to {id}: {answers:?}"))
    };
    let opened = by_id(0);
    let server_info = match era {
        Era::Legacy => &opened["result"]["serverInfo"],
        Era::Modern => &opened["result"]["_meta"]["io.modelcontextprotocol/serverInfo"],
    };
    assert_eq!(server_info["name"], "horsegirl", "{opened}");
    (1..=calls.len()).map(by_id).collect()
}

fn call(tool: &str, arguments: &Value) -> Value {
    json!({ "method": "tools/call", "params": { "name": tool, "arguments": arguments } })
}

/// The result of a tool that returns JSON: `isError` is false, and the one
/// text block holds the same JSON as `structuredContent`.
fn structured(answer: &Value) -> Value {
    let result = &answer["result"];
    assert_eq!(result["isError"], false, "{answer}");
    let content = result["content"].as_array().expect("content is an array");
    assert_eq!(content.len(), 1, "{answer}");
    assert_eq!(content[0]["type"], "text");
    let block: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(block, result["structuredContent"]);
    result["structuredContent"].clone()
}

/// What `horsegirl check --json` prints for `source`, as one array.
fn cli_diagnostics(source: &str) -> Value {
    let out = horsegirl(&["check", "--json"], source);
    let lines = text(&out.stdout);
    let parsed = lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap());
    Value::Array(parsed.collect())
}

/// Three errors with a safe fix, one with none, two warnings and a note with
/// a safe fix. The note sits past a two-byte letter, so a column that counts
/// bytes shows.
const MIXED: &str =
    "Café --> Payments\nPayments -> Bank\nOrders -> Paymnts\nC -> API@v2\nshow flwo\nAlone\nA {\n";

#[test]
fn the_server_lists_nine_tools_and_their_schemas() {
    let answers = session(&[json!({ "method": "tools/list" })]);
    let tools = answers[0]["result"]["tools"].as_array().unwrap().clone();
    let mut names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "add", "check", "describe", "draw", "fix", "fmt", "query", "spec", "suggest"
        ]
    );
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        assert!(tool["description"].as_str().is_some_and(|d| !d.is_empty()));
        assert_eq!(tool["inputSchema"]["type"], "object", "{name}");
        if name == "spec" {
            assert!(tool.get("outputSchema").is_none(), "{tool}");
            continue;
        }
        let mut required: Vec<&str> = tool["inputSchema"]["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();
        required.sort_unstable();
        let want: &[&str] = match name {
            "add" => &["fact", "source"],
            "query" => &["question", "source"],
            _ => &["source"],
        };
        assert_eq!(required, want, "{name}");
        assert_eq!(tool["outputSchema"]["type"], "object", "{name}");
    }
    // A client that maps a schema onto one type per value rejects a list.
    let list = answers[0]["result"].to_string();
    assert!(!list.contains("\"type\":["), "{list}");
}

/// The committed tool list. The schemas are derived from Rust types, so a
/// renamed field changes the contract without a visible diff in the source.
/// This file makes the change visible in review.
const TOOLS: &str = "tests/golden/tools.json";

/// The tool list in both eras is the committed golden file, byte for byte.
/// `HORSEGIRL_BLESS=1` writes the list that the server sends.
#[test]
fn the_tool_list_is_the_committed_contract_in_both_eras() {
    let list = |era| {
        let answers = session_in(era, &[json!({ "method": "tools/list" })]);
        answers[0]["result"]["tools"].clone()
    };
    let legacy = list(Era::Legacy);
    assert_eq!(list(Era::Modern), legacy);
    let got = serde_json::to_string_pretty(&legacy).unwrap() + "\n";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(TOOLS);
    if std::env::var_os("HORSEGIRL_BLESS").is_some() {
        std::fs::write(&path, &got).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        got == want,
        "the tool schemas moved; read the diff, then run \
         HORSEGIRL_BLESS=1 cargo test -p horsegirl --test mcp. They are now:\n{got}"
    );
}

/// The formats that JSON Schema 2020-12 defines. schemars writes others, such
/// as `uint32`, and a client validator warns on each one.
const FORMATS: [&str; 19] = [
    "date-time",
    "date",
    "time",
    "duration",
    "email",
    "idn-email",
    "hostname",
    "idn-hostname",
    "ipv4",
    "ipv6",
    "uri",
    "uri-reference",
    "iri",
    "iri-reference",
    "uuid",
    "uri-template",
    "json-pointer",
    "relative-json-pointer",
    "regex",
];

/// Every `format` keyword under `value`, with the path to it.
fn formats(value: &Value, path: &str, found: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                // A property that is named `format` holds a schema, not a string.
                if let ("format", Value::String(format)) = (key.as_str(), child) {
                    found.push((path.to_owned(), format.clone()));
                }
                formats(child, &format!("{path}/{key}"), found);
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                formats(child, &format!("{path}/{index}"), found);
            }
        }
        _ => {}
    }
}

#[test]
fn no_schema_has_a_format_that_json_schema_does_not_define() {
    let answers = session(&[json!({ "method": "tools/list" })]);
    let mut found = Vec::new();
    formats(&answers[0]["result"]["tools"], "", &mut found);
    let unknown: Vec<_> = found
        .iter()
        .filter(|(_, format)| !FORMATS.contains(&format.as_str()))
        .collect();
    assert!(unknown.is_empty(), "{unknown:?}");
}

#[test]
fn the_format_walk_finds_a_format_that_json_schema_does_not_define() {
    let schema = json!({
        "properties": {
            "format": { "type": "string" },
            "line": { "type": "integer", "format": "uint32" },
            "at": { "type": "string", "format": "date-time" }
        }
    });
    let mut found = Vec::new();
    formats(&schema, "", &mut found);
    let unknown: Vec<_> = found
        .iter()
        .filter(|(_, format)| !FORMATS.contains(&format.as_str()))
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(
        unknown,
        [&("/properties/line".to_owned(), "uint32".to_owned())]
    );
}

/// The `check` result for `Café --> Payments`, as `docs/mcp.md` documents it.
/// The note sits past a two-byte letter, so a column that counts bytes shows.
fn documented_check() -> Value {
    let span = |from: u32, to: u32| json!({ "end": { "column": to, "line": 1 }, "start": { "column": from, "line": 1 } });
    json!({
        "diagnostics": [{
            "code": "N0101",
            "fix": {
                "confidence": "safe",
                "description": "Write the line in the canonical form.",
                "edits": [{ "span": span(6, 9), "text": "->" }]
            },
            "message": "`Café --> Payments` is written the way Mermaid writes it. \
                        horsegirl reads it, and the canonical form is `Café -> Payments`.",
            "severity": "note",
            "span": span(1, 18)
        }],
        "errors": 0,
        "notes": 1,
        "warnings": 0
    })
}

#[test]
fn check_after_a_legacy_initialize_returns_the_documented_result() {
    let calls = [call("check", &json!({ "source": "Café --> Payments\n" }))];
    let answers = session_in(Era::Legacy, &calls);
    assert_eq!(structured(&answers[0]), documented_check());
    // A legacy client gets the legacy shape, with no `resultType`.
    assert!(
        answers[0]["result"].get("resultType").is_none(),
        "{}",
        answers[0]
    );
}

#[test]
fn check_with_modern_meta_after_discover_returns_the_same_result() {
    let calls = [call("check", &json!({ "source": "Café --> Payments\n" }))];
    let answers = session_in(Era::Modern, &calls);
    assert_eq!(structured(&answers[0]), documented_check());
    assert_eq!(
        answers[0]["result"]["resultType"], "complete",
        "{}",
        answers[0]
    );
}

#[test]
fn a_modern_request_without_its_meta_is_refused() {
    // Without this, a modern session that fell back to the legacy path would
    // pass the test above unnoticed.
    let input = [
        json!({
            "jsonrpc": "2.0", "id": 0, "method": "server/discover",
            "params": { "_meta": modern_meta() }
        }),
        json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "check", "arguments": { "source": "A -> B\n" } }
        }),
    ];
    let lines: String = input.iter().map(|m| m.to_string() + "\n").collect();
    let out = horsegirl(&["mcp"], &lines);
    let answers: Vec<Value> = text(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let answer = answers
        .iter()
        .find(|a| a["id"] == 1)
        .expect("an answer to 1");
    assert_eq!(answer["error"]["code"], -32602, "{answer}");
}

#[test]
fn spec_returns_the_card_as_text() {
    let answers = session(&[call("spec", &json!({}))]);
    let result = &answers[0]["result"];
    assert_eq!(result["isError"], false);
    assert_eq!(result["content"][0]["text"], horsegirl_core::SPEC);
}

#[test]
fn check_returns_every_diagnostic_with_its_fix_in_one_call() {
    let answers = session(&[call("check", &json!({ "source": MIXED }))]);
    let result = structured(&answers[0]);
    let diagnostics = cli_diagnostics(MIXED);
    let all = diagnostics.as_array().unwrap();
    let severity = |word: &str| all.iter().filter(|d| d["severity"] == word).count();
    assert_eq!(
        result,
        json!({
            "diagnostics": diagnostics,
            "errors": severity("error"),
            "warnings": severity("warning"),
            "notes": severity("note"),
        })
    );
    // Every diagnostic arrives in this one answer, with its fix or `null`.
    assert_eq!(all.len(), 7, "{result}");
    // The E0412 typo fix is suggested (ADR-253), so three fixes are safe.
    let fixes = all.iter().filter(|d| d["fix"]["confidence"] == "safe");
    assert_eq!(fixes.count(), 3, "{result}");
    assert_eq!(
        (severity("error"), severity("warning"), severity("note")),
        (4, 2, 1)
    );
}

#[test]
fn check_of_a_clean_file_returns_no_diagnostic() {
    let answers = session(&[call("check", &json!({ "source": "A -> B\n" }))]);
    assert_eq!(
        structured(&answers[0]),
        json!({ "diagnostics": [], "errors": 0, "warnings": 0, "notes": 0 })
    );
}

#[test]
fn fix_returns_what_the_command_line_writes_and_what_is_left() {
    let answers = session(&[call("fix", &json!({ "source": MIXED }))]);
    let result = structured(&answers[0]);
    let out = horsegirl(&["fix", "--json"], MIXED);
    let fixed = text(&out.stdout);
    assert_ne!(fixed, MIXED);
    assert_eq!(result["source"], fixed.as_str());
    assert_eq!(result["applied"], 3, "{result}");
    let left = cli_diagnostics(&fixed);
    assert_eq!(result["diagnostics"], left);
    let left = left.as_array().unwrap();
    let errors = left.iter().filter(|d| d["severity"] == "error").count();
    assert_eq!(result["errors"], errors);
}

#[test]
fn draw_returns_the_svg_that_the_command_line_prints() {
    let source = "Web app -> API gateway\nAPI gateway -> Orders\nshow flow\n";
    let answers = session(&[call("draw", &json!({ "source": source }))]);
    let result = structured(&answers[0]);
    let picture = text(&horsegirl(&["draw"], source).stdout);
    assert!(picture.starts_with("<svg"), "{picture}");
    assert_eq!(result["svg"], picture.as_str());
    assert_eq!(result["errors"], 0);
}

#[test]
fn draw_returns_one_picture_for_each_show_line() {
    let source = "A -> B\nshow flow\nshow flow of A\n";
    let answers = session(&[call("draw", &json!({ "source": source }))]);
    let result = structured(&answers[0]);
    let pictures = result["pictures"].as_array().unwrap();
    let labels: Vec<&str> = pictures
        .iter()
        .map(|p| p["label"].as_str().unwrap())
        .collect();
    assert_eq!(labels, ["flow", "flow-2"], "{result}");
    assert!(
        pictures
            .iter()
            .all(|p| p["svg"].as_str().unwrap().starts_with("<svg"))
    );
    assert_eq!(result["svg"], pictures[0]["svg"]);
}

#[test]
fn draw_as_text_returns_the_bytes_of_draw_to_text() {
    let source = checkout();
    for (chars, flags) in [(None, vec![]), (Some("boxes"), vec!["--chars", "boxes"])] {
        let mut arguments = json!({ "source": source, "format": "text" });
        if let Some(chars) = chars {
            arguments["chars"] = chars.into();
        }
        let answers = session(&[call("draw", &arguments)]);
        let result = structured(&answers[0]);
        let mut args = vec!["draw", "--to", "text", "-o", "-"];
        args.extend(flags);
        let native = text(&horsegirl(&args, &source).stdout);
        assert_ne!(native, "");
        assert_eq!(result["text"], native.as_str(), "{result}");
        assert_eq!(result["svg"], Value::Null);
        assert_eq!(result["pictures"][0]["text"], native.as_str());
        assert_eq!(result["pictures"][0]["svg"], Value::Null);
        assert_eq!(result["errors"], 0);
    }
}

#[test]
fn draw_as_text_wider_than_its_width_gives_e0306_and_no_picture() {
    let source = checkout();
    let answers = session(&[call(
        "draw",
        &json!({ "source": source, "format": "text", "width": 30 }),
    )]);
    let result = structured(&answers[0]);
    assert_eq!(result["text"], Value::Null, "{result}");
    assert_eq!(result["pictures"], json!([]));
    assert_eq!(result["errors"], 1);
    assert_eq!(result["diagnostics"][0]["code"], "E0306");
    let message = result["diagnostics"][0]["message"].as_str().unwrap();
    assert!(message.contains("the limit is 30"), "{message}");
}

#[test]
fn draw_refuses_a_text_option_without_format_text() {
    let answers = session(&[call("draw", &json!({ "source": "A -> B\n", "width": 40 }))]);
    let result = &answers[0]["result"];
    assert_eq!(result["isError"], true, "{result}");
    let reason = result["content"][0]["text"].as_str().unwrap();
    assert!(reason.contains("format"), "{reason}");
}

#[test]
fn draw_of_a_file_with_an_error_returns_no_svg_and_the_diagnostics() {
    let answers = session(&[call("draw", &json!({ "source": MIXED }))]);
    let result = structured(&answers[0]);
    assert_eq!(result["svg"], Value::Null);
    assert_eq!(result["pictures"], json!([]));
    assert_eq!(result["diagnostics"], cli_diagnostics(MIXED));
}

#[test]
fn a_tool_that_cannot_run_returns_is_error_with_the_reason() {
    let answers = session(&[
        call(
            "draw",
            &json!({ "source": "A -> B\nshow matrix\n", "format": "text" }),
        ),
        call("check", &json!({})),
        call("render", &json!({ "source": "A -> B\n" })),
    ]);
    let lens = &answers[0]["result"];
    assert_eq!(lens["isError"], true, "{lens}");
    let reason = lens["content"][0]["text"].as_str().unwrap();
    assert!(
        reason.contains("`show matrix`") && reason.contains("draws as SVG only"),
        "{reason}"
    );
    let missing = &answers[1]["result"];
    assert_eq!(missing["isError"], true, "{missing}");
    assert!(
        missing["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("source")
    );
    assert_eq!(answers[2]["error"]["code"], -32602, "{}", answers[2]);
}

#[test]
fn config_prints_an_entry_that_starts_this_binary() {
    let out = horsegirl(&["mcp", "--config"], "");
    assert_eq!(out.status.code(), Some(0));
    let config: Value = serde_json::from_slice(&out.stdout).unwrap();
    let server = &config["mcpServers"]["horsegirl"];
    assert_eq!(server["args"], json!(["mcp"]));
    let command = server["command"].as_str().unwrap();
    let binary = std::fs::canonicalize(env!("CARGO_BIN_EXE_horsegirl")).unwrap();
    assert_eq!(std::fs::canonicalize(command).unwrap(), binary);
}

#[test]
fn an_unexpected_argument_exits_2() {
    let out = horsegirl(&["mcp", "--port"], "");
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("`--port`"));
}

/// A client that waits for each answer before it sends the next request, as
/// an agent does when it reads one result to write the next call.
struct Client {
    child: std::process::Child,
    lines: std::io::Lines<std::io::BufReader<std::process::ChildStdout>>,
    next: u64,
}

impl Client {
    fn open() -> Client {
        let mut child = Command::new(env!("CARGO_BIN_EXE_horsegirl"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the binary runs");
        let stdout = child.stdout.take().expect("stdout is piped");
        let lines = std::io::BufRead::lines(std::io::BufReader::new(stdout));
        let mut client = Client {
            child,
            lines,
            next: 0,
        };
        let opened = client.request(&json!({
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "scripted", "version": "0" }
            }
        }));
        assert_eq!(opened["result"]["serverInfo"]["name"], "horsegirl");
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        client
    }

    fn send(&mut self, message: &Value) {
        let stdin = self.child.stdin.as_mut().expect("stdin is piped");
        writeln!(stdin, "{message}").expect("the request is written");
        stdin.flush().expect("the request is sent");
    }

    fn request(&mut self, call: &Value) -> Value {
        let id = self.next;
        self.next += 1;
        let mut request = call.clone();
        request["jsonrpc"] = json!("2.0");
        request["id"] = json!(id);
        self.send(&request);
        loop {
            let line = self.lines.next().expect("an answer").expect("a line");
            let answer: Value = serde_json::from_str(&line).expect("each line is JSON");
            if answer["id"] == json!(id) {
                return answer;
            }
        }
    }

    /// Calls `tool` and returns its `structuredContent`.
    fn call(&mut self, tool: &str, arguments: &Value) -> Value {
        structured(&self.request(&call(tool, arguments)))
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Closing standard input ends the server.
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

/// The agent loop on one source, through the server alone: each call takes
/// the text that the call before it returned.
#[test]
fn an_agent_reads_the_card_then_checks_fixes_adds_describes_and_draws_one_source() {
    let mut client = Client::open();
    let card = client.request(&call("spec", &json!({})));
    assert_eq!(card["result"]["content"][0]["text"], horsegirl_core::SPEC);

    let source = "Web app --> API gateway\nAPI gateway -> Payments\nPayments { owner: Commerce }\nshow flwo\n";
    let checked = client.call("check", &json!({ "source": source }));
    assert_eq!(
        (&checked["errors"], &checked["notes"]),
        (&json!(1), &json!(1)),
        "{checked}"
    );

    let fixed = client.call("fix", &json!({ "source": source }));
    assert_eq!(fixed["applied"], 2, "{fixed}");
    assert_eq!(fixed["errors"], 0, "{fixed}");
    let source = fixed["source"].as_str().unwrap().to_owned();
    assert_eq!(
        source,
        "Web app -> API gateway\nAPI gateway -> Payments\nPayments { owner: Commerce }\nshow flow\n"
    );

    let added = client.call(
        "add",
        &json!({ "source": source, "fact": "Payments -> Bank\nAPI gateway { owner: Platform }" }),
    );
    assert_eq!(added["refusal"], Value::Null, "{added}");
    let grown = added["source"].as_str().unwrap().to_owned();
    assert!(grown.starts_with(&source), "{grown}");
    assert_eq!(
        added["added"],
        json!([
            { "line": 5, "text": "Payments -> Bank" },
            { "line": 6, "text": "API gateway { owner: Platform }" }
        ])
    );

    let described = client.call("describe", &json!({ "source": grown }));
    let picture = &described["pictures"][0];
    assert_eq!(picture["label"], "flow");
    assert_eq!(picture["things"], 4, "{described}");
    assert_eq!(picture["links"], 3, "{described}");
    assert_eq!(
        picture["deepest_path"],
        json!(["Web app", "API gateway", "Payments", "Bank"])
    );
    assert_eq!(
        picture["handoffs"],
        json!([{ "from": "API gateway", "to": "Payments", "from_owner": "Platform", "to_owner": "Commerce" }])
    );
    assert_eq!(picture["overlaps"], 0);

    let drawn = client.call("draw", &json!({ "source": grown }));
    let svg = drawn["svg"].as_str().unwrap();
    assert!(svg.starts_with("<svg"), "{drawn}");
    assert!(svg.contains("Bank"), "{svg}");
}

#[test]
fn fmt_returns_what_the_command_line_prints() {
    let source = "B->C\n\n\nA  ->  B\n";
    let result = structured(&session(&[call("fmt", &json!({ "source": source }))])[0]);
    let printed = text(&horsegirl(&["fmt"], source).stdout);
    assert_eq!(result["source"], printed.as_str(), "{result}");
    assert_eq!(result["errors"], 0);
}

#[test]
fn fmt_of_a_file_that_does_not_parse_returns_no_source_and_the_errors() {
    let source = "A {\n";
    let result = structured(&session(&[call("fmt", &json!({ "source": source }))])[0]);
    assert_eq!(result["source"], Value::Null, "{result}");
    assert_eq!(result["diagnostics"], cli_diagnostics(source));
    assert!(result["errors"].as_u64().unwrap() > 0, "{result}");
}

#[test]
fn fmt_of_a_name_that_quotes_cannot_hold_is_an_error_with_the_reason() {
    let answers = session(&[call("fmt", &json!({ "source": "A -> #b\"c\n" }))]);
    let result = &answers[0]["result"];
    assert_eq!(result["isError"], true, "{result}");
    let reason = result["content"][0]["text"].as_str().unwrap();
    assert!(reason.contains("`#b\"c`"), "{reason}");
}

#[test]
fn add_returns_the_text_that_the_command_line_writes() {
    let source = "Web app -> API\nAPI { owner: Platform }";
    let fact = "API -> Orders\nWeb app -> API";
    let result =
        structured(&session(&[call("add", &json!({ "source": source, "fact": fact }))])[0]);
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("mcp-add");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.horse");
    std::fs::write(&file, source).unwrap();
    let out = horsegirl(&["add", file.to_str().unwrap(), fact], "");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let written = std::fs::read_to_string(&file).unwrap();
    assert_eq!(result["source"], written.as_str());
    assert_eq!(
        result["added"],
        json!([{ "line": 3, "text": "API -> Orders" }])
    );
    assert_eq!(
        result["present"],
        json!([{ "line": 1, "text": "Web app -> API" }])
    );
    assert_eq!(result["refusal"], Value::Null);
}

#[test]
fn add_of_a_fact_that_the_file_contradicts_is_refused_and_returns_the_text_as_it_was() {
    let source = "API { owner: Platform }\n";
    let answers = session(&[call(
        "add",
        &json!({ "source": source, "fact": "API { owner: Commerce }" }),
    )]);
    let result = structured(&answers[0]);
    assert_eq!(result["source"], source);
    assert_eq!(result["added"], json!([]));
    let message = result["refusal"]["message"].as_str().unwrap();
    assert!(message.contains("owner: Platform"), "{message}");
    assert_eq!(result["refusal"]["diagnostics"], json!([]));
}

#[test]
fn add_to_a_file_with_an_error_is_refused_with_the_errors_of_the_file() {
    let source = "A {\n";
    let answers = session(&[call("add", &json!({ "source": source, "fact": "B -> C" }))]);
    let result = structured(&answers[0]);
    assert_eq!(result["source"], source);
    let refusal = &result["refusal"];
    assert_eq!(refusal["checked"], source);
    let errors: Vec<Value> = cli_diagnostics(source)
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "error")
        .cloned()
        .collect();
    assert_eq!(refusal["diagnostics"], Value::Array(errors), "{result}");
}

fn checkout() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/checkout.horse");
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn describe_returns_the_json_and_the_text_that_the_command_line_prints() {
    let source = checkout();
    let (result, json_line) = described_as_on_the_command_line(&source);
    // The size keeps the digits of the command line.
    assert!(
        json_line.contains("\"width\":1181.66,\"height\":170,"),
        "{json_line}"
    );
    let wire = serde_json::to_string(&result["pictures"][0]).unwrap();
    assert!(wire.contains("\"height\":170,"), "{wire}");
}

/// The result of the `describe` tool for `source`, checked against what
/// `horsegirl describe` and `describe --json` print, and the JSON line.
fn described_as_on_the_command_line(source: &str) -> (Value, String) {
    let result = structured(&session(&[call("describe", &json!({ "source": source }))])[0]);
    let json_line = text(&horsegirl(&["describe", "--json"], source).stdout);
    let mut want: Value = serde_json::from_str(json_line.trim_end()).unwrap();
    let label = want.as_object_mut().unwrap().remove("picture").unwrap();
    let printed = text(&horsegirl(&["describe"], source).stdout);
    want["label"] = label;
    want["text"] = json!(printed.trim_end_matches('\n'));
    assert_eq!(result["pictures"], json!([want]));
    assert_eq!(result["errors"], 0);
    (result, json_line)
}

#[test]
fn describe_returns_the_story_of_a_sequence() {
    let source = checkout().replace("show flow", "show sequence of checkout");
    let (result, _) = described_as_on_the_command_line(&source);
    let picture = &result["pictures"][0];
    assert_eq!(picture["story"]["name"], "checkout");
    assert_eq!(picture["story"]["steps"], 7);
    assert_eq!(picture["story"]["columns"][0], "Web app");
    let text = picture["text"].as_str().unwrap();
    assert!(
        text.starts_with("Sequence of checkout: 7 steps between 8 things.\nColumns: Web app,"),
        "{text}"
    );
}

#[test]
fn describe_returns_the_lanes_and_the_step_of_each_handoff() {
    let source = checkout().replace("show flow", "show lanes of checkout");
    let (result, _) = described_as_on_the_command_line(&source);
    let picture = &result["pictures"][0];
    assert_eq!(picture["story"]["lanes"][0], "Apps");
    assert_eq!(picture["story"]["columns"], json!([]));
    assert_eq!(picture["handoffs"][2]["step"], 4);
    let text = picture["text"].as_str().unwrap();
    assert!(
        text.starts_with("Lanes of checkout: 7 steps across 5 owners. 6 handoffs.\n"),
        "{text}"
    );
}

#[test]
fn describe_of_a_file_with_an_error_returns_no_picture_and_the_diagnostics() {
    let result = structured(&session(&[call("describe", &json!({ "source": MIXED }))])[0]);
    assert_eq!(result["pictures"], json!([]));
    assert_eq!(result["diagnostics"], cli_diagnostics(MIXED));
}

#[test]
fn suggest_returns_what_the_command_line_prints_as_json() {
    // The owners of `owned` are stated on groups alone.
    let owned = "Ward { owner: Nursing }\nDesk { owner: Front }\nWard { Nurse }\n\
                 Desk { Phone }\nNurse -> Phone\n";
    for source in [
        checkout(),
        "A -> B\n".to_owned(),
        "A\n".to_owned(),
        owned.to_owned(),
    ] {
        let result = structured(&session(&[call("suggest", &json!({ "source": source }))])[0]);
        let lines = text(&horsegirl(&["suggest", "--json"], &source).stdout);
        let want: Vec<Value> = lines
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(result, json!({ "lenses": want }), "{source}");
    }
}

#[test]
fn query_returns_the_answer_that_the_command_line_prints() {
    let source = checkout();
    for question in [
        "reaches Postgres",
        "owners of checkout",
        "paths \"Web app\" to Notify",
    ] {
        let arguments = json!({ "source": source, "question": question });
        let result = structured(&session(&[call("query", &arguments)])[0]);
        let printed = text(&horsegirl(&["query", question], &source).stdout);
        assert_eq!(
            result["answer"],
            printed.trim_end_matches('\n'),
            "{question}"
        );
        assert_eq!(result["errors"], 0);
    }
}

#[test]
fn query_of_a_file_with_an_error_returns_no_answer_and_the_diagnostics() {
    let arguments = json!({ "source": MIXED, "question": "from Payments" });
    let result = structured(&session(&[call("query", &arguments)])[0]);
    assert_eq!(result["answer"], Value::Null);
    assert_eq!(result["diagnostics"], cli_diagnostics(MIXED));
}

#[test]
fn query_that_cannot_be_asked_is_an_error_with_the_reason() {
    let answers = session(&[
        call(
            "query",
            &json!({ "source": "A -> B\n", "question": "who owns A" }),
        ),
        call(
            "query",
            &json!({ "source": "A -> B\n", "question": "from Z" }),
        ),
    ]);
    for answer in &answers {
        assert_eq!(answer["result"]["isError"], true, "{answer}");
    }
    let form = answers[0]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(form.contains("paths A to B"), "{form}");
    let name = answers[1]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(name.contains("named Z. Did you mean A?"), "{name}");
}

#[test]
fn a_load_line_is_e0800_because_the_server_reads_no_file() {
    let source = "load data/calls.csv\nA -> B\nshow flow { thickness: calls }\n";
    let answers = session(&[
        call("check", &json!({ "source": source })),
        call("draw", &json!({ "source": source })),
    ]);
    let checked = structured(&answers[0]);
    assert_eq!(checked["errors"], 1, "{checked}");
    assert_eq!(checked["diagnostics"][0]["code"], "E0800");
    let message = checked["diagnostics"][0]["message"].as_str().unwrap();
    assert!(message.contains("reads no files"), "{message}");
    let drawn = structured(&answers[1]);
    assert_eq!(drawn["svg"], Value::Null, "{drawn}");
    let answers = session(&[call("fmt", &json!({ "source": source }))]);
    let formatted = structured(&answers[0]);
    assert_eq!(formatted["diagnostics"][0]["code"], "E0800", "{formatted}");
}

#[test]
fn draw_and_describe_keep_the_places_of_a_seed() {
    let before = include_str!("../../horsegirl-core/tests/edits/compiler/v0.horse");
    let after = include_str!("../../horsegirl-core/tests/edits/compiler/v1.horse");
    let svg_of = |source: &str, seed: &Value| {
        let arguments = json!({ "source": source, "seed": seed });
        structured(&session(&[call("draw", &arguments)])[0])
    };
    let seen = svg_of(before, &Value::Null)["svg"].clone();
    let fresh = svg_of(after, &Value::Null);
    let kept = svg_of(after, &seen);
    assert_ne!(kept["svg"], fresh["svg"]);
    assert_eq!(kept["diagnostics"], fresh["diagnostics"]);
    // The picture that keeps the places reads back as its own `desc`.
    let arguments = json!({ "source": after, "seed": seen });
    let read = structured(&session(&[call("describe", &arguments)])[0]);
    let words = read["pictures"][0]["text"].as_str().expect("a text");
    let svg = kept["svg"].as_str().expect("an svg").replace("&gt;", ">");
    assert!(svg.contains(words));

    let bad = svg_of(after, &json!("<svg></svg>"));
    assert_eq!(bad["svg"], fresh["svg"]);
    assert_eq!(bad["diagnostics"][0]["code"], "N0900", "{bad}");

    let arguments = json!({ "source": after, "format": "text", "seed": seen });
    let text = &session(&[call("draw", &arguments)])[0];
    assert_eq!(text["result"]["isError"], true, "{text}");
}

#[test]
fn each_note_of_a_seed_is_there_once() {
    let source = format!("A -> B\n{}show matrix\n", "show flow\n".repeat(3));
    let arguments = json!({ "source": source, "seed": "<svg></svg>" });
    let got = structured(&session(&[call("draw", &arguments)])[0]);
    let notes: Vec<&str> = got["diagnostics"]
        .as_array()
        .expect("an array")
        .iter()
        .filter(|d| d["code"] == "N0900")
        .map(|d| d["message"].as_str().expect("a message"))
        .collect();
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(
        notes[1].contains("`show matrix` has no places"),
        "{notes:?}"
    );
}

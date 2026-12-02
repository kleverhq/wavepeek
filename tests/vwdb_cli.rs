#![cfg(feature = "vwdb")]

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

mod common;
use common::{fixture_path, wavepeek_cmd};

fn recording(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("WAVEPEEK_VWDB_TEST_DIR").expect("run just test-vwdb"))
        .join(name)
        .join("ida.db/ida.vwdb")
}

fn corpus(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("ONDAS_FIXTURES_DIR").expect("run inside ./dev"))
        .join("vwdb")
        .join(name)
        .join("waveform.vwdb")
}

fn run(path: &Path, args: &[&str], output_mode: &str) -> String {
    let output = wavepeek_cmd()
        .args(args)
        .arg("--waves")
        .arg(path)
        .arg(output_mode)
        .output()
        .unwrap();
    assert!(output.status.success(), "{path:?} {args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{path:?} {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn run_json(path: &Path, args: &[&str]) -> Value {
    serde_json::from_str(&run(path, args, "--json")).unwrap()
}

fn assert_parity(name: &str, args: &[&str]) -> Value {
    let vcd = run_json(&fixture_path(&format!("{name}.vcd")), args);
    let vwdb = run_json(&recording(name), args);
    assert_eq!(vwdb, vcd, "{name}: {args:?}");
    assert_eq!(vwdb["diagnostics"], json!([]));
    assert!(!vwdb["data"].as_array().unwrap().is_empty());
    vwdb
}

#[test]
fn metadata_hierarchy_and_points() {
    let info = assert_parity("m2_core", &["info"]);
    assert_eq!(info["data"][0]["time_end"], "10ns");
    let scope = assert_parity("m2_core", &["scope", "--filter", "^top[.]cpu$"]);
    let cpu = scope["data"][0]["path"].as_str().unwrap();
    let signal = run_json(
        &recording("m2_core"),
        &["signal", "--scope", cpu, "--filter", "^valid$"],
    );
    let row = &signal["data"][0];
    let path = row["path"].as_str().unwrap();
    assert_eq!(path, "top.cpu.valid");
    assert_eq!(row["width"], 1);
    assert_parity("m2_core", &["value", "--signals", path, "--at", "5ns"]);
    let result = assert_parity(
        "m2_core",
        &[
            "value",
            "--signals",
            &format!("{path},top.data,{path}"),
            "--at",
            "5ns",
            "--at",
            "0ns",
            "--at",
            "5ns",
        ],
    );
    assert_eq!(result["data"].as_array().unwrap().len(), 3);
    assert_eq!(result["data"][0]["signals"][2]["value"], "1'h1");
    assert_eq!(result["data"][1]["signals"][0]["value"], "1'h0");
}

#[test]
fn inclusive_boundary_property_generic_and_jsonl_match_vcd() {
    let name = "m2_core";
    let change = [
        "change",
        "--signals",
        "top.cpu.valid",
        "--from",
        "5ns",
        "--to",
        "5ns",
        "--on",
        "*",
        "--sample-mode",
        "native",
    ];
    let result = assert_parity(name, &change);
    assert_eq!(result["data"][0]["time"], "5ns");
    let vcd = run(&fixture_path("m2_core.vcd"), &change, "--jsonl");
    let vwdb = run(&recording(name), &change, "--jsonl");
    assert_eq!(vwdb, vcd);
    assert_parity(
        name,
        &[
            "property",
            "--on",
            "top.cpu.valid",
            "--sample-mode",
            "native",
            "--eval",
            "top.cpu.valid",
        ],
    );
    assert_parity(
        name,
        &[
            "extract",
            "generic",
            "--on",
            "posedge top.clk",
            "--when",
            "1",
            "--payload",
            "top.data",
        ],
    );
}

#[test]
fn axi_transfer_matches_vcd() {
    let result = assert_parity(
        "extract_global_include",
        &[
            "extract",
            "axi",
            "--profile",
            "axi4-lite",
            "--include",
            r"^top\.(aclk|arvalid|arready|araddr)$",
            "--max",
            "1",
        ],
    );
    assert_eq!(result["data"][0]["payload"]["araddr"], "32'h00001234");
}

#[test]
fn native_enum_label_selects_the_recorded_value() {
    let input = corpus("vwdb0000-enum-core");
    let result = run_json(
        &input,
        &[
            "property",
            "--from",
            "0ns",
            "--to",
            "9ns",
            "--on",
            "top.alternate.value",
            "--sample-mode",
            "native",
            "--eval",
            "top.alternate.value == type(top.alternate.value)::RUN",
        ],
    );
    assert_eq!(result["diagnostics"], json!([]));
    assert_eq!(
        result["data"],
        json!([
            {"time": "4ns", "sample_time": "4ns", "kind": "assert"},
            {"time": "9ns", "sample_time": "9ns", "kind": "deassert"},
        ])
    );
}

#[test]
fn native_character_values_support_point_change_and_extract() {
    let input = corpus("vwdb0090-late-character-values");
    let point = run_json(
        &input,
        &[
            "value",
            "--path-style",
            "logical",
            "--scope",
            r#""""#,
            "--at",
            "5ns,9ns",
            "--signals",
            "message,ready",
        ],
    );
    assert_eq!(
        point["data"],
        json!([
            {"time":"5000000fs","signals":[
                {"path":r#""".message"#,"relative_path":"message","value":"","value_kind":"string"},
                {"path":r#""".ready"#,"relative_path":"ready","value":"1'h0"}
            ]},
            {"time":"9000000fs","signals":[
                {"path":r#""".message"#,"relative_path":"message","value":"A\"\\Z","value_kind":"string"},
                {"path":r#""".ready"#,"relative_path":"ready","value":"1'h0"}
            ]}
        ])
    );

    let change = run_json(
        &input,
        &[
            "change",
            "--path-style",
            "logical",
            "--scope",
            r#""""#,
            "--on",
            "message",
            "--sample-mode",
            "native",
            "--to",
            "14ns",
            "--signals",
            "message,chars",
        ],
    );
    let rows = change["data"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, (time, value)) in rows.iter().zip([
        ("5000000fs", ""),
        ("7000000fs", "A\"\\Z"),
        ("11000000fs", "AZ!"),
    ]) {
        assert_eq!(row["time"], time);
        assert_eq!(row["sample_time"], time);
        assert_eq!(
            row["signals"],
            json!([
                {"path":r#""".message"#,"relative_path":"message","value":value,"value_kind":"string"},
                {"path":r#""".chars"#,"relative_path":"chars","value":value,"value_kind":"string"}
            ])
        );
    }

    let extract = [
        "extract",
        "generic",
        "--path-style",
        "logical",
        "--scope",
        r#""""#,
        "--on",
        "posedge ready",
        "--from",
        "20ns",
        "--when",
        "1",
        "--payload",
        "scalar_char,ready",
    ];
    let result = run_json(&input, &extract);
    assert_eq!(
        result["data"],
        json!([{"time":"24000000fs","sample_time":"23999999fs","source":"transfer","payload":[
            {"path":r#""".scalar_char"#,"relative_path":"scalar_char","value":"\0","value_kind":"string"},
            {"path":r#""".ready"#,"relative_path":"ready","value":"1'h0"}
        ]}])
    );
    let stream = run(&input, &extract, "--jsonl");
    let records: Vec<Value> = stream
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(records.len(), 3);
    assert_eq!(records[0]["type"], "begin");
    assert_eq!(records[1]["type"], "data");
    assert_eq!(records[1]["data"], result["data"][0]);
    assert_eq!(records[2]["type"], "end");
}

#[test]
fn native_character_values_report_missing_and_non_ascii() {
    let input = corpus("vwdb0090-late-character-values");
    for (signal, time, message) in [
        ("message", "4ns", "has no value"),
        ("zero_length", "6ns", "has no value"),
        ("message", "15ns", "non-ASCII string"),
    ] {
        let output = wavepeek_cmd()
            .args([
                "value",
                "--path-style",
                "logical",
                "--scope",
                r#""""#,
                "--signals",
                signal,
                "--at",
                time,
                "--json",
            ])
            .arg("--waves")
            .arg(&input)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let fatal: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(fatal["type"], "fatal");
        assert_eq!(fatal["code"], "WPK-F0004");
        assert!(
            fatal["message"].as_str().unwrap().contains(message),
            "{fatal}"
        );
    }
}

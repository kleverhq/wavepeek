use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

mod common;
use common::wavepeek_cmd;

const HEADER: &str = "\
$timescale 1ns $end
$scope module top $end
$var wire 1 c clk $end
$var wire 8 b bits $end
$var real 1 r temp $end
$var string 1 s msg $end
$upscope $end
$enddefinitions $end
";

fn write_vcd(directory: &Path, samples: &str) -> PathBuf {
    let vcd = directory.join("wave.vcd");
    fs::write(&vcd, format!("{HEADER}{samples}")).unwrap();
    vcd
}

fn convert_to_fst(vcd: &Path) -> PathBuf {
    let fst = vcd.with_extension("fst");
    let output = Command::new("vcd2fst").arg(vcd).arg(&fst).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    fst
}

fn run(wave: &Path, args: &[&str], mode: &[&str]) -> Output {
    wavepeek_cmd()
        .args(args)
        .args(["--scope", "top", "--waves"])
        .arg(wave)
        .args(mode)
        .output()
        .unwrap()
}

fn records(output: &Output) -> Vec<Value> {
    std::str::from_utf8(&output.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn raw_values_match_in_all_output_modes_on_vcd_and_fst() {
    let directory = tempfile::tempdir().unwrap();
    let vcd = write_vcd(
        directory.path(),
        r#"#0
0c
b00111100 b
r0.5 r
s2.5 s
#5
1c
r2.5 r
swait\040\"ack\"\n\\\000 s
#10
0c
s s
#15
1c
s8'h3c s
"#,
    );
    let fst = convert_to_fst(&vcd);
    let at = [
        "value",
        "--at",
        "5ns,10ns,15ns,5ns",
        "--signals",
        "bits,temp,msg,bits",
    ];
    let change = [
        "change",
        "--on",
        "posedge clk",
        "--sample-mode",
        "native",
        "--to",
        "5ns",
        "--signals",
        "bits,temp,msg,bits",
    ];
    let extract = [
        "extract",
        "generic",
        "--on",
        "posedge clk",
        "--when",
        "1",
        "--to",
        "5ns",
        "--payload",
        "bits,temp,msg,bits",
    ];
    for wave in [&vcd, &fst] {
        for (args, human, column) in [
            (
                at.as_slice(),
                "@5ns bits=8'h3c temp=2.5 msg=\"wait \\\"ack\\\"\\n\\\\\\u0000\" bits=8'h3c\n\
                 @10ns bits=8'h3c temp=2.5 msg=\"\" bits=8'h3c\n\
                 @15ns bits=8'h3c temp=2.5 msg=\"8'h3c\" bits=8'h3c\n\
                 @5ns bits=8'h3c temp=2.5 msg=\"wait \\\"ack\\\"\\n\\\\\\u0000\" bits=8'h3c\n",
                "signals",
            ),
            (
                change.as_slice(),
                "@5ns bits=8'h3c temp=2.5 msg=\"wait \\\"ack\\\"\\n\\\\\\u0000\" bits=8'h3c\n",
                "signals",
            ),
            (
                extract.as_slice(),
                "@5ns sample@4ns bits=8'h3c temp=0.5 msg=\"2.5\" bits=8'h3c\n",
                "payload",
            ),
        ] {
            let text = run(wave, args, &[]);
            assert!(text.status.success(), "{text:?}");
            assert_eq!(std::str::from_utf8(&text.stdout).unwrap(), human);

            let json = run(wave, args, &["--json"]);
            let jsonl = run(wave, args, &["--jsonl"]);
            assert!(json.status.success(), "{json:?}");
            assert!(jsonl.status.success(), "{jsonl:?}");
            let json = records(&json);
            let rows = json[0]["data"].as_array().unwrap();
            let stream = records(&jsonl);
            assert_eq!(stream.first().unwrap()["type"], "begin");
            assert_eq!(stream.last().unwrap()["type"], "end");
            assert_eq!(
                stream[1..stream.len() - 1]
                    .iter()
                    .map(|record| &record["data"])
                    .collect::<Vec<_>>(),
                rows.iter().collect::<Vec<_>>()
            );
            let (real, text) = if column == "payload" {
                assert_eq!(rows[0]["source"], "transfer");
                assert_eq!(rows[0]["sample_time"], "4ns");
                ("0.5", "2.5")
            } else {
                ("2.5", "wait \"ack\"\n\\\0")
            };
            assert_eq!(rows[0]["time"], "5ns");
            assert_eq!(
                rows[0][column],
                json!([
                    {"path":"top.bits","relative_path":"bits","value":"8'h3c"},
                    {"path":"top.temp","relative_path":"temp","value":real,"value_kind":"real"},
                    {"path":"top.msg","relative_path":"msg","value":text,"value_kind":"string"},
                    {"path":"top.bits","relative_path":"bits","value":"8'h3c"}
                ])
            );
            if args[0] == "value" {
                assert_eq!(
                    rows[2]["signals"][2],
                    json!({"path":"top.msg","relative_path":"msg","value":"8'h3c","value_kind":"string"})
                );
            }
        }

        let output = run(
            wave,
            &[
                "change",
                "--signals",
                "temp,msg",
                "--on",
                "*",
                "--sample-mode",
                "native",
                "--row-mode",
                "sparse",
                "--row-values",
                "delta",
            ],
            &["--json"],
        );
        assert!(output.status.success(), "{output:?}");
        let result = records(&output);
        let rows = result[0]["data"].as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["signals"].as_array().unwrap().len(), 2);
        assert_eq!(
            rows[1..],
            [
                json!({"time":"10ns","sample_time":"10ns","signals":[
                    {"path":"top.msg","relative_path":"msg","value":"","value_kind":"string"}
                ]}),
                json!({"time":"15ns","sample_time":"15ns","signals":[
                    {"path":"top.msg","relative_path":"msg","value":"8'h3c","value_kind":"string"}
                ]}),
            ]
        );
    }
}

#[test]
fn change_sparse_and_delta_compare_the_sampled_real_values() {
    let directory = tempfile::tempdir().unwrap();
    let vcd = write_vcd(
        directory.path(),
        "\
#0
0c
r0.0 r
#1
1c
#2
0c
#3
1c
r-0.0 r
#4
0c
#5
1c
rNaN r
#6
0c
#7
1c
r-NaN r
#8
0c
#9
1c
rinf r
#10
0c
#11
1c
r-inf r
",
    );
    let args = [
        "change",
        "--signals",
        "temp",
        "--on",
        "posedge clk",
        "--sample-mode",
        "native",
        "--row-values",
        "delta",
        "--json",
    ];
    for (mode, expected) in [
        (
            "dense",
            vec![
                Some("0.0"),
                Some("-0.0"),
                Some("NaN"),
                None,
                Some("Infinity"),
                Some("-Infinity"),
            ],
        ),
        (
            "sparse",
            vec![
                Some("-0.0"),
                Some("NaN"),
                Some("Infinity"),
                Some("-Infinity"),
            ],
        ),
    ] {
        let output = run(&vcd, &args, &["--row-mode", mode]);
        assert!(output.status.success(), "{output:?}");
        let records = records(&output);
        let rows = records[0]["data"].as_array().unwrap();
        assert_eq!(
            rows.iter()
                .map(|row| row["signals"][0]["value"].as_str())
                .collect::<Vec<_>>(),
            expected
        );
    }
    let output = run(
        &vcd,
        &[
            "value",
            "--at",
            "1ns,3ns,5ns,7ns,9ns,11ns",
            "--signals",
            "temp",
        ],
        &[],
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        std::str::from_utf8(&output.stdout).unwrap(),
        "@1ns temp=0.0\n@3ns temp=-0.0\n@5ns temp=NaN\n@7ns temp=NaN\n@9ns temp=Infinity\n@11ns temp=-Infinity\n"
    );
}

#[test]
fn typed_payload_read_errors_preserve_point_atomicity_and_range_streaming() {
    let directory = tempfile::tempdir().unwrap();
    let vcd = write_vcd(
        directory.path(),
        "#0\n0c\nsok s\n#5\n1c\n#10\n0c\n#14\nsé s\n#15\n1c\n",
    );
    let fst = convert_to_fst(&vcd);
    let point = ["value", "--signals", "msg", "--at", "5ns,15ns"];
    let change = [
        "change",
        "--signals",
        "msg",
        "--on",
        "posedge clk",
        "--max",
        "1",
    ];
    let extract = [
        "extract",
        "generic",
        "--payload",
        "msg",
        "--on",
        "posedge clk",
        "--when",
        "1",
        "--max",
        "1",
    ];
    for (args, range) in [
        (point.as_slice(), false),
        (&change[..], true),
        (&extract[..], true),
    ] {
        for mode in ["--json", "--jsonl"] {
            let output = run(&fst, args, &[mode]);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let records = records(&output);
            let fatal = records.last().unwrap();
            assert_eq!(fatal["type"], "fatal");
            assert_eq!(fatal["code"], "WPK-F0004");
            assert!(
                fatal["message"]
                    .as_str()
                    .unwrap()
                    .contains("non-ASCII string")
            );
            if range && mode == "--jsonl" {
                assert_eq!(records.len(), 3);
                assert_eq!(records[0]["type"], "begin");
                assert_eq!(records[1]["type"], "data");
                assert_eq!(records[1]["data"]["time"], "5ns");
                assert_eq!(fatal["seq"], 2);
            } else {
                assert_eq!(records.len(), 1);
                if mode == "--jsonl" {
                    assert_eq!(fatal["seq"], 0);
                }
            }
        }
    }
}

#[test]
fn missing_typed_samples_fail_at_point_and_range() {
    let directory = tempfile::tempdir().unwrap();
    let vcd = write_vcd(
        directory.path(),
        "#0\n0c\n#5\n1c\n#6\nr0.0 r\ns s\n#10\n0c\n",
    );
    for signal in ["temp", "msg"] {
        let point = ["value", "--at", "6ns,5ns", "--signals", signal];
        let change = ["change", "--on", "posedge clk", "--signals", signal];
        let extract = [
            "extract",
            "generic",
            "--on",
            "posedge clk",
            "--when",
            "1",
            "--payload",
            signal,
        ];
        for (args, is_range) in [
            (point.as_slice(), false),
            (&change[..], true),
            (&extract[..], true),
        ] {
            let output = run(&vcd, args, &["--jsonl"]);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let stream = records(&output);
            let fatal = stream.last().unwrap();
            assert_eq!(fatal["type"], "fatal");
            assert_eq!(fatal["code"], "WPK-F0004");
            assert_eq!(
                fatal["message"],
                format!("signal 'top.{signal}' has no value at or before requested time")
            );
            assert_eq!(fatal["seq"], usize::from(is_range));
            assert_eq!(stream.len(), 1 + usize::from(is_range));
            if is_range {
                assert_eq!(stream[0]["type"], "begin");
            }
        }
    }
}

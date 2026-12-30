//! Real parse, highlight, fold, and outline checks for every registry language (#1535).
#![cfg(feature = "grammars")]

use srx_editor::syntax::{Grammar, SyntaxAnalysis, analyze};
use srx_editor::{ByteOffset, scope_id_for_name};
use srx_index::BUILTIN_LANGUAGES;

struct Sample {
    id: &'static str,
    path: &'static str,
    source: &'static str,
    /// `(needle, scope)`: the first byte of the first `needle` occurrence carries `scope`.
    highlights: &'static [(&'static str, &'static str)],
    /// Zero-based `(start_line, end_line)` regions that must be foldable.
    folds: &'static [(u64, u64)],
    outline: &'static [&'static str],
}

const SAMPLES: &[Sample] = &[
    Sample {
        id: "rust",
        path: "a.rs",
        source: "// note\npub struct Point {\n    x: u32,\n}\n\nfn main() {\n    let s = \"hi\";\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("fn main", "keyword"),
            ("\"hi\"", "string"),
        ],
        folds: &[(1, 3), (5, 7)],
        outline: &["Point", "main"],
    },
    Sample {
        id: "typescript",
        path: "a.ts",
        source: "// note\ninterface Shape {\n  area(): number;\n}\nclass Box {\n  size() {\n    return 1;\n  }\n}\nconst run = () => {\n  return \"go\";\n};\n",
        highlights: &[
            ("// note", "comment"),
            ("interface", "keyword"),
            ("\"go\"", "string"),
        ],
        folds: &[(1, 3), (4, 8), (5, 7), (9, 11)],
        outline: &["Shape", "Box", "size", "run"],
    },
    Sample {
        id: "typescript",
        path: "a.tsx",
        source: "function App() {\n  return (\n    <div className=\"x\">\n      hi\n    </div>\n  );\n}\n",
        highlights: &[("function", "keyword"), ("\"x\"", "string")],
        folds: &[(0, 6), (2, 4)],
        outline: &["App"],
    },
    Sample {
        id: "javascript",
        path: "a.jsx",
        source: "// note\nfunction greet(name) {\n  return <b>\n    {name}\n  </b>;\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("function", "keyword"),
            ("greet", "function"),
        ],
        folds: &[(1, 5), (2, 4)],
        outline: &["greet"],
    },
    Sample {
        id: "python",
        path: "a.py",
        source: "# note\nclass Dog:\n    def bark(self):\n        return \"woof\"\n\ndef main():\n    pass\n",
        highlights: &[
            ("# note", "comment"),
            ("class", "keyword"),
            ("\"woof\"", "string"),
        ],
        folds: &[(1, 3), (2, 3), (5, 6)],
        outline: &["Dog", "bark", "main"],
    },
    Sample {
        id: "go",
        path: "a.go",
        source: "// note\npackage main\n\ntype Cat struct {\n\tname string\n}\n\nfunc main() {\n\tprintln(\"meow\")\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("func", "keyword"),
            ("\"meow\"", "string"),
        ],
        folds: &[(3, 5), (7, 9)],
        outline: &["Cat", "main"],
    },
    Sample {
        id: "c",
        path: "a.c",
        source: "// note\nstruct point {\n  int x;\n};\n\nint add(int a, int b) {\n  return a + b;\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("return", "keyword"),
            ("int add", "type"),
        ],
        folds: &[(1, 3), (5, 7)],
        outline: &["point", "add"],
    },
    Sample {
        id: "cpp",
        path: "a.cpp",
        source: "// note\nnamespace geo {\nclass Circle {\n public:\n  double area() {\n    return 3.14;\n  }\n};\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("namespace", "keyword"),
            ("3.14", "number"),
        ],
        folds: &[(1, 8), (2, 7), (4, 6)],
        outline: &["geo", "Circle", "area"],
    },
    Sample {
        id: "json",
        path: "a.json",
        source: "{\n  \"name\": \"srx\",\n  \"deps\": [\n    1\n  ]\n}\n",
        highlights: &[("\"srx\"", "string"), ("1", "number")],
        folds: &[(0, 5), (2, 4)],
        outline: &["name", "deps"],
    },
    Sample {
        id: "toml",
        path: "a.toml",
        source: "# note\n[package]\nname = \"srx\"\nedition = 2024\n\n[deps]\na = \"1\"\n",
        highlights: &[
            ("# note", "comment"),
            ("\"srx\"", "string"),
            ("2024", "number"),
        ],
        folds: &[(1, 3), (5, 6)],
        outline: &["package", "deps"],
    },
    Sample {
        id: "yaml",
        path: "a.yaml",
        source: "# note\njobs:\n  build:\n    steps: 3\n  test:\n    steps: 4\nname: \"ci\"\n",
        highlights: &[("# note", "comment"), ("3", "number"), ("\"ci\"", "string")],
        folds: &[(1, 5), (2, 3), (4, 5)],
        outline: &["jobs", "name"],
    },
    Sample {
        id: "markdown",
        path: "a.md",
        source: "# Title\n\ntext `code`\n\n## Usage\n\n```sh\nrun\n```\n",
        highlights: &[("Title", "keyword"), ("code", "string"), ("run", "string")],
        folds: &[(0, 8), (4, 8), (6, 8)],
        outline: &["Title", "Usage"],
    },
    Sample {
        id: "html",
        path: "a.html",
        source: "<!-- note -->\n<main id=\"app\">\n  <p>\n    hi\n  </p>\n</main>\n",
        highlights: &[
            ("<!-- note", "comment"),
            ("main", "keyword"),
            ("app", "string"),
        ],
        folds: &[(1, 5), (2, 4)],
        outline: &["#app"],
    },
    Sample {
        id: "css",
        path: "a.css",
        source: "/* note */\n.card {\n  width: 10px;\n}\n",
        highlights: &[("/* note", "comment"), ("10", "number")],
        folds: &[(1, 3)],
        outline: &[".card"],
    },
    Sample {
        id: "shell",
        path: "a.sh",
        source: "# note\ngreet() {\n  echo \"hi\"\n}\nif true; then\n  greet\nfi\n",
        highlights: &[
            ("# note", "comment"),
            ("if true", "keyword"),
            ("\"hi\"", "string"),
        ],
        folds: &[(1, 3), (4, 6)],
        outline: &["greet"],
    },
    Sample {
        id: "sql",
        path: "a.sql",
        source: "-- note\nCREATE TABLE users (\n  id INT,\n  name TEXT DEFAULT 'x'\n);\nSELECT id\nFROM users;\n",
        highlights: &[
            ("-- note", "comment"),
            ("CREATE", "keyword"),
            ("'x'", "string"),
        ],
        folds: &[(1, 4), (5, 6)],
        outline: &["users"],
    },
    Sample {
        id: "zig",
        path: "a.zig",
        source: "// note\nconst Point = struct {\n    x: u32,\n};\n\npub fn main() void {\n    const s = \"hi\";\n}\n",
        highlights: &[
            ("// note", "comment"),
            ("pub fn", "keyword"),
            ("\"hi\"", "string"),
        ],
        folds: &[(1, 3), (5, 7)],
        outline: &["Point", "main"],
    },
];

fn run(sample: &Sample) -> SyntaxAnalysis {
    let grammar =
        Grammar::for_path(sample.path).unwrap_or_else(|| panic!("no grammar for {}", sample.id));
    analyze(grammar, sample.source).unwrap_or_else(|e| panic!("{}: {e}", sample.path))
}

#[test]
fn every_registry_language_and_extension_has_a_grammar() {
    for lang in BUILTIN_LANGUAGES {
        for ext in lang.extensions {
            assert!(
                Grammar::for_path(&format!("f.{ext}")).is_some(),
                "{} .{ext}",
                lang.id
            );
        }
        assert!(
            SAMPLES.iter().any(|s| s.id == lang.id),
            "no parse sample for {}",
            lang.id
        );
    }
}

#[test]
fn every_sample_parses_without_errors() {
    for sample in SAMPLES {
        assert!(!run(sample).has_errors, "parse errors in {}", sample.path);
    }
}

#[test]
fn every_sample_highlights_expected_scopes() {
    let mut missing = Vec::new();
    for sample in SAMPLES {
        let analysis = run(sample);
        for pair in analysis.tokens.windows(2) {
            assert!(
                pair[0].range.end <= pair[1].range.start,
                "{}: overlap",
                sample.path
            );
        }
        for (needle, scope) in sample.highlights {
            let at = ByteOffset(sample.source.find(needle).expect_in(sample.path) as u64);
            let found = analysis
                .tokens
                .iter()
                .find(|t| t.range.start <= at && at < t.range.end)
                .map(|t| t.scope_id);
            if found != Some(scope_id_for_name(scope)) {
                missing.push(format!(
                    "{}: {needle:?} want {scope} got {found:?}",
                    sample.path
                ));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn every_sample_folds_expected_regions() {
    let mut missing = Vec::new();
    for sample in SAMPLES {
        let analysis = run(sample);
        for want in sample.folds {
            if !analysis.folds.contains(want) {
                missing.push(format!(
                    "{}: want {want:?} got {:?}",
                    sample.path, analysis.folds
                ));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn every_sample_produces_its_outline() {
    let mut wrong = Vec::new();
    for sample in SAMPLES {
        let names: Vec<String> = run(sample).outline.into_iter().map(|s| s.name).collect();
        if names != sample.outline {
            wrong.push(format!(
                "{}: want {:?} got {names:?}",
                sample.path, sample.outline
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

trait ExpectIn {
    fn expect_in(self, path: &str) -> usize;
}

impl ExpectIn for Option<usize> {
    fn expect_in(self, path: &str) -> usize {
        self.unwrap_or_else(|| panic!("needle missing in {path}"))
    }
}

/// The `map` indexer reports definitions from the grammar outline for every language.
#[test]
fn map_indexes_definitions_in_every_registry_language() {
    let root = std::env::temp_dir().join(format!("srx-index-map-grammars-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap_or_else(|e| panic!("mkdir: {e}"));
    for sample in SAMPLES {
        std::fs::write(root.join(sample.path), sample.source)
            .unwrap_or_else(|e| panic!("write {}: {e}", sample.path));
    }
    let mut missing = Vec::new();
    for sample in SAMPLES {
        let analysis = run(sample);
        let Some(symbol) = analysis.outline.last() else {
            continue;
        };
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_srx-index"))
            .arg("map")
            .arg("--workspace")
            .arg(&root)
            .args(["--query", &symbol.name, "--json"])
            .output()
            .unwrap_or_else(|e| panic!("spawn: {e}"));
        let response: srx_proto::MapRpcResponse = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|e| panic!("json: {e}: {}", String::from_utf8_lossy(&output.stderr)));
        let kind = if sample.id == "markdown" {
            "heading"
        } else {
            "symbol"
        };
        let line = symbol.line + 1;
        if !response
            .nodes
            .iter()
            .any(|n| n.file_path == sample.path && u64::from(n.line) == line && n.kind == kind)
        {
            missing.push(format!("{}:{line} {}", sample.path, symbol.name));
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    assert!(missing.is_empty(), "{missing:#?}");
}

/// Body-less signatures were indexed by the line scanner; the outline must keep them.
#[test]
fn rust_outline_keeps_body_less_signatures() {
    let source = "trait Area {\n    fn area(&self) -> f64;\n}\n";
    let names: Vec<String> = analyze(Grammar::Rust, source)
        .map(|a| a.outline.into_iter().map(|s| s.name).collect())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(names, ["Area", "area"]);
}

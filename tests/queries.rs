//! Every query of the extension, against the grammar at the commit that `extension.toml` pins.

mod grammar;

use std::{collections::BTreeMap, fs, path::Path};

use tree_sitter::{Language, Node, Parser, Query, QueryCursor, StreamingIterator, Tree};

const LANGUAGE: &str = "languages/snacc";

fn root(path: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn source(path: &str) -> String {
    fs::read_to_string(root(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn parse(language: &Language, text: &str) -> Tree {
    let mut parser = Parser::new();
    parser.set_language(language).unwrap();
    parser.parse(text, None).unwrap()
}

struct Found<'a> {
    capture: String,
    node: Node<'a>,
    text: String,
}

/// What a query of the extension captures in a sample, in the order of the patterns that matched.
fn captures<'a>(language: &Language, query: &str, tree: &'a Tree, text: &str) -> Vec<Found<'a>> {
    let query = Query::new(language, &source(&format!("{LANGUAGE}/{query}.scm"))).unwrap();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&query, tree.root_node(), text.as_bytes());
    let mut found = Vec::new();
    while let Some(one) = matches.next() {
        for capture in one.captures() {
            found.push((
                one.pattern_index,
                Found {
                    capture: query.capture_names()[capture.index as usize].to_string(),
                    node: capture.node,
                    text: text[capture.node.byte_range()].to_string(),
                },
            ));
        }
    }
    found.sort_by_key(|(pattern, _)| *pattern);
    found.into_iter().map(|(_, one)| one).collect()
}

/// Asserts that a query captures each of these in a sample.
fn expect(query: &str, sample: &str, wanted: &[(&str, &str)]) {
    let language = grammar::load();
    let text = source(sample);
    let tree = parse(&language, &text);
    let found = captures(&language, query, &tree, &text);
    for (capture, part) in wanted {
        assert!(
            found
                .iter()
                .any(|one| one.capture == *capture && one.text == *part),
            "{query}.scm does not capture @{capture} on {part:?} in {sample}"
        );
    }
}

const SHAPES: &str = "tests/samples/shapes.sn";
const GREET: &str = "tests/samples/greet.sn";
const TODO: &str = "tests/samples/todo.sn";

#[test]
fn every_query_compiles() {
    let language = grammar::load();
    let mut seen = 0;
    for entry in fs::read_dir(root(LANGUAGE)).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|one| one == "scm") {
            let text = fs::read_to_string(&path).unwrap();
            if let Err(error) = Query::new(&language, &text) {
                panic!("{}: {error}", path.display());
            }
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn a_wrong_node_name_fails() {
    let language = grammar::load();
    let error = Query::new(&language, "(function_definition) @function").unwrap_err();
    assert_eq!(error.kind, tree_sitter::QueryErrorKind::NodeType);
}

#[test]
fn samples_parse() {
    let language = grammar::load();
    for sample in [SHAPES, GREET, TODO] {
        assert!(
            !parse(&language, &source(sample)).root_node().has_error(),
            "{sample}"
        );
    }
}

/// The color of a word is the last capture that fits it, as in Zed.
#[test]
fn highlights() {
    let language = grammar::load();
    let text = source(SHAPES);
    let tree = parse(&language, &text);
    let colors: BTreeMap<usize, (String, String)> = captures(&language, "highlights", &tree, &text)
        .into_iter()
        .map(|one| (one.node.start_byte(), (one.text, one.capture)))
        .collect();
    for (part, color) in [
        ("// A thing with a size.", "comment"),
        ("Sized", "type"),
        ("Shape", "type"),
        ("Circle", "constructor"),
        ("size", "function"),
        ("radius", "property"),
        ("other", "variable.parameter"),
        ("self", "variable.special"),
        ("main", "function"),
        ("interface", "keyword"),
        ("mut", "keyword"),
        ("0", "number"),
        ("->", "operator"),
    ] {
        assert!(
            colors
                .values()
                .any(|(text, capture)| text == part && capture == color),
            "no {part:?} colored as {color}"
        );
    }
}

#[test]
fn runnables() {
    expect(
        "runnables",
        SHAPES,
        &[("run", "main"), ("SNACC_TEST", "sizes add")],
    );
    expect(
        "runnables",
        GREET,
        &[("run", "main"), ("SNACC_TEST", "nobody, one and many")],
    );
    expect(
        "runnables",
        TODO,
        &[
            ("run", "main"),
            ("SNACC_TEST", "tasks are still there the next time"),
        ],
    );

    // One button for `main`, and none for a name that cannot be passed on.
    let language = grammar::load();
    let text = source(SHAPES);
    let tree = parse(&language, &text);
    let run: Vec<String> = captures(&language, "runnables", &tree, &text)
        .into_iter()
        .filter(|one| one.capture == "run")
        .map(|one| one.text)
        .collect();
    assert_eq!(run, ["main", "sizes add"]);
}

#[test]
fn every_tag_has_a_task() {
    let language = grammar::load();
    let query = Query::new(&language, &source(&format!("{LANGUAGE}/runnables.scm"))).unwrap();
    let tasks = source(&format!("{LANGUAGE}/tasks.json"));
    for pattern in 0..query.pattern_count() {
        for setting in query.property_settings(pattern) {
            let tag = setting.value.as_deref().unwrap();
            assert!(
                tasks.contains(&format!("\"tags\": [\"{tag}\"]")),
                "no task for {tag}"
            );
        }
    }
}

#[test]
fn outline() {
    expect(
        "outline",
        SHAPES,
        &[
            ("name", "Sized"),
            ("name", "Shape"),
            ("name", "size"),
            ("name", "+"),
            ("name", "main"),
            ("name", "\"sizes add\""),
            ("context", "test"),
            ("annotation", "// A thing with a size."),
        ],
    );
    expect(
        "outline",
        TODO,
        &[("name", "Command"), ("name", "load"), ("name", "file")],
    );
}

#[test]
fn textobjects() {
    expect(
        "textobjects",
        SHAPES,
        &[("function.inside", "self.size() + other.size()")],
    );
    expect(
        "textobjects",
        TODO,
        &[("class.around", "Task := (text: str, done: bool = False)")],
    );
    expect(
        "textobjects",
        GREET,
        &[("comment.around", "// Says hello to everybody you name.")],
    );
}

#[test]
fn brackets() {
    expect(
        "brackets",
        SHAPES,
        &[
            ("open", "("),
            ("close", "]"),
            ("open", "{"),
            ("close", "\""),
        ],
    );
}

#[test]
fn indents() {
    expect(
        "indents",
        SHAPES,
        &[("end", "}"), ("end", "]"), ("end", ")")],
    );
}

#[test]
fn injections() {
    expect(
        "injections",
        GREET,
        &[("injection.content", "// Says hello to everybody you name.")],
    );
}

#[test]
fn overrides() {
    expect(
        "overrides",
        SHAPES,
        &[
            ("string", "\"sizes add\""),
            ("comment.inclusive", "// A thing with a size."),
        ],
    );
}

#[test]
fn debugger() {
    expect(
        "debugger",
        SHAPES,
        &[
            ("debug-variable", "total"),
            ("debug-variable", "shape"),
            ("debug-variable", "other"),
            ("debug-variable", "r"),
        ],
    );
}

/// All of the examples of snacc, which are not part of this repository.
#[test]
#[ignore = "needs SNACC_EXAMPLES, the examples directory of a snacc checkout"]
fn examples() {
    let directory = std::env::var("SNACC_EXAMPLES").expect("SNACC_EXAMPLES is not set");
    let language = grammar::load();
    let mut files = vec![std::path::PathBuf::from(directory)];
    let mut parsed = 0;
    let mut broken = Vec::new();
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(
                fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        } else if path.extension().is_some_and(|one| one == "sn") {
            parsed += 1;
            if parse(&language, &fs::read_to_string(&path).unwrap())
                .root_node()
                .has_error()
            {
                broken.push(path);
            }
        }
    }
    assert!(parsed > 0, "no .sn file there");
    assert!(broken.is_empty(), "the grammar cannot read {broken:#?}");
}

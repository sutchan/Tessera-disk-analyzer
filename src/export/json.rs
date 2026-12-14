use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use crate::format::human_size;
use crate::model::{NodeId, NodeKind, Tree};

use super::ExportOptions;

/// Writes a structured JSON report. Returns the number of bytes written.
pub fn write_json(tree: &Tree, path: &Path, opts: ExportOptions) -> io::Result<u64> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "{{")?;
    writeln!(out, "  \"tool\": \"tessera\",")?;
    writeln!(out, "  \"version\": \"{}\",", env!("CARGO_PKG_VERSION"))?;
    writeln!(
        out,
        "  \"root\": {},",
        json_string(&tree.root_path.to_string_lossy())
    )?;
    writeln!(out, "  \"scanned_at\": {},", tree.scanned_at)?;
    writeln!(out, "  \"scanned_at_note\": \"unix seconds\",")?;
    writeln!(out, "  \"elapsed_ms\": {},", tree.elapsed_ms)?;
    writeln!(out, "  \"cancelled\": {},", tree.cancelled)?;
    writeln!(out, "  \"permission_errors\": {},", tree.permission_errors)?;
    writeln!(out, "  \"skipped_symlinks\": {},", tree.skipped_links)?;
    writeln!(out, "  \"ads_streams\": {},", tree.total_streams())?;
    writeln!(out, "  \"ads_bytes\": {},", tree.total_stream_bytes())?;
    writeln!(out, "  \"total_bytes\": {},", tree.total_size())?;
    writeln!(out, "  \"total_files\": {},", tree.total_files())?;
    writeln!(out, "  \"total_dirs\": {},", tree.total_dirs())?;
    writeln!(out, "  \"tree\":")?;
    // Iterative traversal: a hand-built or deeply nested tree cannot exhaust
    // the call stack regardless of path depth.
    write_tree_json(&mut out, tree, opts)?;
    writeln!(out)?;
    writeln!(out, "}}")?;
    out.flush()?;
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    Ok(bytes)
}

enum Step {
    Node {
        id: NodeId,
        depth: u16,
        is_root: bool,
    },
    ChildPrefix {
        first: bool,
    },
    CloseChildren {
        had_children: bool,
    },
}

fn write_tree_json<W: Write>(out: &mut W, tree: &Tree, opts: ExportOptions) -> io::Result<()> {
    let mut stack = vec![Step::Node {
        id: tree.root,
        depth: 0,
        is_root: true,
    }];
    while let Some(step) = stack.pop() {
        match step {
            Step::ChildPrefix { first } => {
                if !first {
                    write!(out, ",")?;
                }
                writeln!(out)?;
                write!(out, "  ")?;
            }
            Step::CloseChildren { had_children } => {
                if had_children {
                    writeln!(out)?;
                }
                write!(out, "]")?;
                write!(out, "}}")?;
            }
            Step::Node { id, depth, is_root } => {
                let node = tree.node(id);
                // `--min-size` trims below the scan root; the root itself is
                // the document anchor and stays an object even when undersized.
                if !is_root && node.size < opts.min_size {
                    write!(out, "null")?;
                    continue;
                }
                write!(out, "{{")?;
                write!(out, "\"name\": {},", json_string(&node.name))?;
                write!(
                    out,
                    "\"type\": \"{}\",",
                    match node.kind {
                        NodeKind::Dir => "dir",
                        NodeKind::File => "file",
                    }
                )?;
                write!(out, "\"bytes\": {},", node.size)?;
                write!(out, "\"size\": {},", json_string(&human_size(node.size)))?;
                write!(out, "\"files\": {},", node.files)?;
                write!(out, "\"dirs\": {}", node.dirs)?;
                if node.streams > 0 {
                    write!(
                        out,
                        ", \"ads_streams\": {}, \"ads_bytes\": {}",
                        node.streams, node.stream_bytes
                    )?;
                }
                if !node.is_dir() {
                    write!(out, "}}")?;
                    continue;
                }
                write!(out, ", \"children\": [")?;
                if opts.max_depth.map(|max| depth >= max).unwrap_or(false) {
                    write!(out, "]}}")?;
                    continue;
                }
                let children: Vec<NodeId> = tree
                    .children(id)
                    .iter()
                    .copied()
                    .filter(|child| tree.node(*child).size >= opts.min_size)
                    .collect();
                stack.push(Step::CloseChildren {
                    had_children: !children.is_empty(),
                });
                for (index, child) in children.into_iter().enumerate().rev() {
                    stack.push(Step::Node {
                        id: child,
                        depth: depth.saturating_add(1),
                        is_root: false,
                    });
                    stack.push(Step::ChildPrefix { first: index == 0 });
                }
            }
        }
    }
    Ok(())
}

/// Escapes one UTF-8 string for a JSON document.
fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

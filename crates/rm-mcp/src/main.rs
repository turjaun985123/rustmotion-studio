//! `rustmotion-mcp` binary: MCP server for RustMotion
//! Studio — stdio by default, streamable HTTP with `--http`.
//! See docs/MCP.md for client configuration.
#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(rm_mcp::run_from_args(&args));
}

//! `rustmotion-mcp` binary: MCP stdio server for RustMotion
//! Studio. See docs/MCP.md for client configuration.
#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(rm_mcp::run_stdio_from_args(&args));
}

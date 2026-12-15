//! `rustmotion local-first ...`: CLI surface for the
//! local-first external substitutes (docs/mega/
//! local-first-wave.md). Loopback/local only.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Subcommand;
use rm_distributed::local_first as lf;

use crate::{log_event, CliError};

#[derive(Subcommand)]
pub enum LocalFirstCommand {
    /// Run the loopback share/review/webhook/job-API/
    /// object/telemetry server (127.0.0.1 only).
    Serve {
        #[arg(long, default_value_t = 8790)]
        port: u16,
        #[arg(long)]
        token: String,
        /// HMAC secret for share tokens and webhooks.
        #[arg(long)]
        secret: String,
        #[arg(long)]
        root: PathBuf,
        /// Loopback port of a webhook receiver, if any.
        #[arg(long)]
        webhook_port: Option<u16>,
    },
    /// Consent-gated telemetry: grant/revoke/send.
    Telemetry {
        #[arg(long)]
        consent_file: PathBuf,
        /// grant | revoke | send
        #[arg(long)]
        action: String,
        #[arg(long, default_value_t = 8790)]
        port: u16,
        #[arg(long, default_value = "cli_run")]
        feature: String,
    },
    /// Artifact put/get through a backend
    /// (local dir, or loopback object server with --port).
    Artifact {
        /// put | get | list
        #[arg(long)]
        action: String,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        port: Option<u16>,
        #[arg(long, default_value = "")]
        token: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Signed local marketplace index: verify/install.
    Marketplace {
        /// verify | install | analytics
        #[arg(long)]
        action: String,
        #[arg(long)]
        index: PathBuf,
        #[arg(long)]
        key_file: PathBuf,
        #[arg(long)]
        package: Option<String>,
        #[arg(long, default_value = "0.1.0")]
        engine_version: String,
        #[arg(long)]
        dest: Option<PathBuf>,
        #[arg(long)]
        analytics_log: Option<PathBuf>,
    },
    /// Offline versioned docs bundle: build/search.
    Docs {
        /// build | search
        #[arg(long)]
        action: String,
        #[arg(long)]
        docs_dir: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "0.1.0")]
        version: String,
        #[arg(long)]
        query: Option<String>,
    },
}

fn validation(e: String) -> CliError {
    CliError::validation(e)
}

pub fn cmd_local_first(command: LocalFirstCommand) -> Result<(), CliError> {
    match command {
        LocalFirstCommand::Serve {
            port,
            token,
            secret,
            root,
            webhook_port,
        } => {
            let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
            let server = lf::LocalFirstServer::bind(
                addr,
                lf::ServerConfig {
                    token,
                    secret: secret.into_bytes(),
                    root,
                    preview_frames: BTreeMap::new(),
                    reviews: Vec::new(),
                    webhook_target: webhook_port.map(|p| format!("127.0.0.1:{p}").parse().unwrap()),
                },
            )
            .map_err(validation)?;
            let bound = server.addr();
            let _stop = server.spawn();
            log_event(serde_json::json!({
                "event": "local-first-serve",
                "addr": bound.to_string(),
                "loopback_only": true,
            }));
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
        LocalFirstCommand::Telemetry {
            consent_file,
            action,
            port,
            feature,
        } => {
            let store = lf::ConsentStore::new(consent_file);
            match action.as_str() {
                "grant" => store
                    .save(lf::Consent {
                        telemetry: true,
                        crash: true,
                    })
                    .map_err(validation)?,
                "revoke" => store.save(lf::Consent::default()).map_err(validation)?,
                "send" => {
                    let event = lf::TelemetryEvent::new(&feature, 1, env!("CARGO_PKG_VERSION"))
                        .map_err(validation)?;
                    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
                    lf::send_telemetry(store.load(), addr, &event).map_err(validation)?;
                }
                other => return Err(validation(format!("unknown telemetry action {other:?}"))),
            }
            log_event(serde_json::json!({
                "event": "local-first-telemetry",
                "action": action,
                "consent": store.load(),
            }));
            Ok(())
        }
        LocalFirstCommand::Artifact {
            action,
            root,
            port,
            token,
            key,
            file,
        } => {
            let backend: Box<dyn lf::ArtifactBackend> = match (root, port) {
                (Some(root), _) => Box::new(lf::FsBackend::local(root)),
                (None, Some(port)) => Box::new(
                    lf::LoopbackHttpBackend::new(
                        format!("127.0.0.1:{port}").parse().unwrap(),
                        token,
                    )
                    .map_err(validation)?,
                ),
                (None, None) => {
                    return Err(validation("artifact needs --root or --port".into()));
                }
            };
            match action.as_str() {
                "put" => {
                    let file = file.ok_or_else(|| validation("put needs --file".into()))?;
                    let bytes = std::fs::read(&file).map_err(|e| CliError::io(e.to_string()))?;
                    let meta = backend.put(&key, &bytes).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-artifact-put",
                        "backend": backend.kind(),
                        "meta": meta,
                    }));
                }
                "get" => {
                    let dest = file.ok_or_else(|| validation("get needs --file".into()))?;
                    let (n, cache_hit) =
                        lf::download_resumable(backend.as_ref(), &key, &dest, 64 * 1024, 3)
                            .map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-artifact-get",
                        "backend": backend.kind(),
                        "bytes": n,
                        "cache_hit": cache_hit,
                    }));
                }
                "list" => {
                    let metas = backend.list(&key).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-artifact-list",
                        "backend": backend.kind(),
                        "objects": metas,
                    }));
                }
                other => return Err(validation(format!("unknown artifact action {other:?}"))),
            }
            Ok(())
        }
        LocalFirstCommand::Marketplace {
            action,
            index,
            key_file,
            package,
            engine_version,
            dest,
            analytics_log,
        } => {
            let key = std::fs::read(&key_file).map_err(|e| CliError::io(e.to_string()))?;
            let signed: lf::SignedIndex = serde_json::from_str(
                &std::fs::read_to_string(&index).map_err(|e| CliError::io(e.to_string()))?,
            )
            .map_err(|e| validation(e.to_string()))?;
            match action.as_str() {
                "verify" => {
                    lf::verify_index(&signed, &key).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-marketplace-verify",
                        "entries": signed.index.entries.len(),
                    }));
                }
                "install" => {
                    let package =
                        package.ok_or_else(|| validation("install needs --package".into()))?;
                    let dest = dest.ok_or_else(|| validation("install needs --dest".into()))?;
                    let installed = lf::install_from_index(
                        &signed,
                        &key,
                        &package,
                        &engine_version,
                        &dest,
                        analytics_log.as_deref(),
                    )
                    .map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-marketplace-install",
                        "package": package,
                        "installed": installed.display().to_string(),
                    }));
                }
                "analytics" => {
                    let log = analytics_log
                        .ok_or_else(|| validation("analytics needs --analytics-log".into()))?;
                    let summary = lf::analytics_summary(&log).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-marketplace-analytics",
                        "counts": summary,
                    }));
                }
                other => {
                    return Err(validation(format!("unknown marketplace action {other:?}")));
                }
            }
            Ok(())
        }
        LocalFirstCommand::Docs {
            action,
            docs_dir,
            out,
            version,
            query,
        } => {
            match action.as_str() {
                "build" => {
                    let docs_dir =
                        docs_dir.ok_or_else(|| validation("build needs --docs-dir".into()))?;
                    let bundle =
                        lf::build_docs_bundle(&docs_dir, &out, &version).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-docs-build",
                        "version": bundle.version,
                        "pages": bundle.pages.len(),
                        "broken_links": bundle.broken_links,
                    }));
                }
                "search" => {
                    let query = query.ok_or_else(|| validation("search needs --query".into()))?;
                    let hits = lf::search_docs(&out.join(&version), &query).map_err(validation)?;
                    log_event(serde_json::json!({
                        "event": "local-first-docs-search",
                        "query": query,
                        "hits": hits,
                    }));
                }
                other => return Err(validation(format!("unknown docs action {other:?}"))),
            }
            Ok(())
        }
    }
}

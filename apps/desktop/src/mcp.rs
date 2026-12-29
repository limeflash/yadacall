//! `--mcp`: the calls library for other programs over stdio, as far as the settings allow it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use yc_app::api::McpAccess;
use yc_app::backend::mcp_access;

use crate::services;

const CHECK: Duration = Duration::from_secs(2);

pub fn is_asked() -> bool {
    std::env::args().any(|arg| arg == "--mcp")
}

pub fn run() -> Result<(), String> {
    let data = std::env::var_os("YC_DATA_DIR").map_or_else(services::data_dir, PathBuf::from);
    let library = std::env::var_os("YADACALL_LIBRARY_DIR").map(PathBuf::from);
    let access = mcp_access(&data);
    if access == McpAccess::Off {
        return Err("access is turned off in YadaCall, Settings, Connections".into());
    }
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let result = runtime.block_on(async {
        tokio::select! {
            served = yc_mcp::serve(Some(data.clone()), library, access == McpAccess::Write) => {
                served.map_err(|e| format!("{e:#}"))
            }
            () = access_changed(&data, access) => {
                Err("the access was changed in YadaCall, connect again".into())
            }
        }
    });
    // The thread reading stdin never returns by itself.
    runtime.shutdown_background();
    result
}

async fn access_changed(data: &Path, granted: McpAccess) {
    while mcp_access(data) == granted {
        tokio::time::sleep(CHECK).await;
    }
}

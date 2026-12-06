//! `clawd-anchor`: Clawd Chain Anchor layer CLI.
//!
//! * `init <name>`: scaffold an Anchor workspace wired to Clawd Chain and
//!   `clawd-anchor-lang`.
//! * `cluster`: print Clawd Chain constants and an Anchor.toml snippet.
//! * `verify-rpc`: check an RPC endpoint reports the Clawd Chain genesis.
//! * `pq-record <authority>`: derive (and with `--fetch`, decode) a PQ key
//!   registry record.
//!
//! Nothing here signs or sends transactions.

use {
    base64::Engine,
    clap::{Parser, Subcommand},
    clawd_chain_cluster as cc,
    clawd_pq_key_registry_interface::{self as reg, state::RegistryRecord},
    serde_json::{json, Value},
    std::{
        fs,
        path::{Path, PathBuf},
        process::ExitCode,
        str::FromStr,
    },
};

const DEFAULT_GIT: &str = "https://github.com/Solizardking/clawd-chain-sdk";

#[derive(Parser)]
#[command(name = "clawd-anchor", version, about = "Clawd Chain Anchor layer CLI")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scaffold a new Clawd Chain Anchor workspace.
    Init {
        /// Project name (kebab-case or snake_case).
        name: String,
        /// Parent directory (default: current directory).
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        /// Use a local clawd-chain-sdk checkout instead of git.
        #[arg(long)]
        sdk_path: Option<PathBuf>,
        /// Git branch of clawd-chain-sdk to depend on.
        #[arg(long, default_value = "main")]
        sdk_branch: String,
        /// Program id to declare (default: placeholder; run `anchor keys sync`).
        #[arg(long)]
        program_id: Option<String>,
    },
    /// Print Clawd Chain constants and an Anchor.toml provider snippet.
    Cluster,
    /// Check that an RPC endpoint is Clawd Chain (genesis hash + version).
    VerifyRpc {
        #[arg(long, default_value = cc::ENDPOINTS.rpc)]
        url: String,
    },
    /// Derive a PQ key registry record address; `--fetch` decodes it from RPC.
    PqRecord {
        authority: String,
        #[arg(long)]
        fetch: bool,
        #[arg(long, default_value = cc::ENDPOINTS.rpc)]
        url: String,
    },
}

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
        Cmd::Init {
            name,
            dir,
            sdk_path,
            sdk_branch,
            program_id,
        } => init(
            &name,
            &dir,
            sdk_path.as_deref(),
            &sdk_branch,
            program_id.as_deref(),
        )
        .map(|p| println!("created {}", p.display())),
        Cmd::Cluster => {
            print!("{}", cluster_text());
            Ok(())
        }
        Cmd::VerifyRpc { url } => verify_rpc(&url),
        Cmd::PqRecord {
            authority,
            fetch,
            url,
        } => pq_record(&authority, fetch, &url),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Placeholder program id for fresh projects (replace with `anchor keys sync`).
pub const PLACEHOLDER_PROGRAM_ID: &str = "11111111111111111111111111111111";

fn names(name: &str) -> Result<(String, String), String> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && name.chars().next().unwrap().is_ascii_alphabetic();
    if !ok {
        return Err(format!("invalid project name {name:?}"));
    }
    let snake = name.replace('-', "_").to_ascii_lowercase();
    Ok((snake.replace('_', "-"), snake))
}

fn render(t: &str, vars: &[(&str, &str)]) -> String {
    vars.iter().fold(t.to_string(), |s, (k, v)| {
        s.replace(&format!("{{{{{k}}}}}"), v)
    })
}

pub fn init(
    name: &str,
    dir: &Path,
    sdk_path: Option<&Path>,
    branch: &str,
    program_id: Option<&str>,
) -> Result<PathBuf, String> {
    let (kebab, snake) = names(name)?;
    let pid = program_id.unwrap_or(PLACEHOLDER_PROGRAM_ID);
    reg_addr(pid)?;
    let root = dir.join(&kebab);
    if root.exists() {
        return Err(format!("{} already exists", root.display()));
    }
    let dep = match sdk_path {
        Some(p) => {
            let p = fs::canonicalize(p).map_err(|e| format!("--sdk-path: {e}"))?;
            format!(
                "{{ path = \"{}\" }}",
                p.join("anchor/clawd-anchor-lang").display()
            )
        }
        None => format!("{{ git = \"{DEFAULT_GIT}\", branch = \"{branch}\" }}"),
    };
    let vars = [
        ("kebab", kebab.as_str()),
        ("snake", snake.as_str()),
        ("program_id", pid),
        ("clawd_dep", dep.as_str()),
    ];
    let prog = root.join("programs").join(&kebab);
    fs::create_dir_all(prog.join("src")).map_err(|e| e.to_string())?;
    let files: [(PathBuf, &str); 5] = [
        (
            root.join("Anchor.toml"),
            include_str!("../templates/Anchor.toml.tpl"),
        ),
        (
            root.join("Cargo.toml"),
            include_str!("../templates/Cargo.toml.tpl"),
        ),
        (
            root.join("README.md"),
            include_str!("../templates/README.md.tpl"),
        ),
        (
            prog.join("Cargo.toml"),
            include_str!("../templates/program.Cargo.toml.tpl"),
        ),
        (
            prog.join("src/lib.rs"),
            include_str!("../templates/lib.rs.tpl"),
        ),
    ];
    for (p, t) in files {
        fs::write(&p, render(t, &vars)).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    fs::write(
        root.join(".gitignore"),
        "target/\n.anchor/\nnode_modules/\n",
    )
    .map_err(|e| e.to_string())?;
    Ok(root)
}

fn reg_addr(s: &str) -> Result<solana_address::Address, String> {
    solana_address::Address::from_str(s).map_err(|_| format!("invalid base58 address {s:?}"))
}

pub fn cluster_text() -> String {
    let e = cc::ENDPOINTS;
    format!(
        "cluster          {}\n\
         validator        {}\n\
         genesis hash     {}\n\
         shred version    {}\n\
         feature set      {}\n\
         rpc              {}\n\
         explorer         {}\n\
         faucet           {}\n\
         api              {}\n\
         mcp              {}\n\
         pq registry      {}\n\
         native token     {} ({} decimals)\n\
         \n# Anchor: pass the RPC URL as the cluster (deploy only after review)\n\
         anchor deploy --provider.cluster {}\n",
        cc::CLUSTER_NAME,
        cc::VALIDATOR_SOFTWARE,
        cc::GENESIS_HASH,
        cc::SHRED_VERSION,
        cc::FEATURE_SET,
        e.rpc,
        e.explorer,
        e.faucet,
        e.api,
        e.mcp,
        reg::PROGRAM_ID,
        cc::CLAWD_SYMBOL,
        cc::CLAWD_DECIMALS,
        e.rpc,
    )
}

fn rpc(url: &str, method: &str, params: Value) -> Result<Value, String> {
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let v: Value = ureq::post(url)
        .send_json(body)
        .map_err(|e| format!("{method}: {e}"))?
        .into_json()
        .map_err(|e| format!("{method}: {e}"))?;
    if let Some(err) = v.get("error") {
        return Err(format!("{method}: {err}"));
    }
    Ok(v["result"].clone())
}

fn verify_rpc(url: &str) -> Result<(), String> {
    let genesis = rpc(url, "getGenesisHash", json!([]))?;
    let genesis = genesis.as_str().unwrap_or_default().to_string();
    let version = rpc(url, "getVersion", json!([]))?;
    println!("rpc            {url}");
    println!("genesis hash   {genesis}");
    println!(
        "solana-core    {}",
        version["solana-core"].as_str().unwrap_or("?")
    );
    println!("feature-set    {}", version["feature-set"]);
    if !cc::is_clawd_chain_genesis(&genesis) {
        return Err(format!(
            "not Clawd Chain: expected genesis {}",
            cc::GENESIS_HASH
        ));
    }
    println!("ok: this endpoint is Clawd Chain");
    Ok(())
}

fn pq_record(authority: &str, fetch: bool, url: &str) -> Result<(), String> {
    let auth = reg_addr(authority)?;
    let (pda, bump) = reg::find_record_address(&auth);
    println!("program   {}", reg::PROGRAM_ID);
    println!("authority {auth}");
    println!("record    {pda} (bump {bump})");
    if !fetch {
        return Ok(());
    }
    let r = rpc(
        url,
        "getAccountInfo",
        json!([pda.to_string(), {"encoding": "base64"}]),
    )?;
    let Some(acc) = r.get("value").filter(|v| !v.is_null()) else {
        println!("status    not registered");
        return Ok(());
    };
    if acc["owner"].as_str() != Some(&reg::PROGRAM_ID.to_string()) {
        return Err(format!(
            "record owned by {}, not the registry",
            acc["owner"]
        ));
    }
    let b64 = acc["data"][0].as_str().ok_or("bad account data")?;
    let data = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| e.to_string())?;
    let rec = RegistryRecord::unpack(&data).map_err(|e| e.to_string())?;
    let schemes: Vec<_> = rec.schemes.iter().map(|s| s.name()).collect();
    println!("status    registered");
    println!("schemes   {}", schemes.join(", "));
    println!(
        "commit    {}",
        rec.commitment
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    println!(
        "deposit   {}",
        cc::format_clawd_with_symbol(rec.deposit_lamports)
    );
    println!(
        "slots     registered {} / updated {}",
        rec.registered_slot, rec.updated_slot
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_writes_project() {
        let tmp = tempfile::tempdir().unwrap();
        let root = init("my-pq-app", tmp.path(), None, "main", None).unwrap();
        let lib = fs::read_to_string(root.join("programs/my-pq-app/src/lib.rs")).unwrap();
        assert!(lib.contains("pub mod my_pq_app"));
        assert!(lib.contains("PqSigner<'info>"));
        let toml = fs::read_to_string(root.join("programs/my-pq-app/Cargo.toml")).unwrap();
        assert!(toml.contains("clawd-chain-sdk\", branch = \"main\""));
        assert!(!toml.contains("{{"));
        let a = fs::read_to_string(root.join("Anchor.toml")).unwrap();
        assert!(a.contains("[programs.localnet]") && a.contains("rpc.clawdchain.trade"));
        assert!(init("my-pq-app", tmp.path(), None, "main", None).is_err());
        assert!(init("1bad", tmp.path(), None, "main", None).is_err());
    }

    #[test]
    fn cluster_text_has_constants() {
        let t = cluster_text();
        assert!(t.contains("BjbvUdJLreJzCfVEQZHi3D4QttNyp3P5mNXEvHw56kBP"));
        assert!(t.contains("ArWFpGyeMPSno5dVwcYoHoCuSR2qA8RMHn845AADPWvD"));
    }
}

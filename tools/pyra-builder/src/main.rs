//! pyra-builder: build, sign and publish the RadioPyra station database
//! (`fresh.pyra`), and test it the way the app uses it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use radiopyra_stations::db::{FacetKind, SearchQuery, StationDb};
use radiopyra_stations::{build, package, update};

#[derive(Parser)]
#[command(
    name = "pyra-builder",
    about = "Build, sign and test the RadioPyra station database"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create a new signing key pair. Keep the secret key private and backed up.
    Keygen {
        #[arg(long)]
        secret_out: PathBuf,
        #[arg(long)]
        public_out: PathBuf,
    },
    /// Download the full station list from Radio-Browser.info (raw JSON).
    Fetch {
        #[arg(long)]
        out: PathBuf,
    },
    /// Build fresh.pyra from a downloaded JSON (or download it with --fetch).
    Build {
        #[arg(long, conflicts_with = "fetch")]
        input: Option<PathBuf>,
        #[arg(long)]
        fetch: bool,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compress, hash and sign a database into a publish folder.
    Pack {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        secret_key: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
        /// How many database files to keep in the publish folder.
        #[arg(long, default_value_t = 3)]
        keep: usize,
    },
    /// Verify a publish folder with a public key.
    Verify {
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
    },
    /// Search a database like the app does.
    Search {
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        country: Option<String>,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long, default_value_t = 15)]
        limit: usize,
        #[arg(default_value = "")]
        text: String,
    },
    /// Show statistics of a database.
    Stats {
        #[arg(long)]
        db: PathBuf,
    },
    /// Write the release manifest (latest.json) for a finished Windows
    /// installer, and sign it when the secret key is given.
    Announce {
        /// The installer users will get, after code signing.
        #[arg(long)]
        setup: PathBuf,
        /// Where the installer can be downloaded (https).
        #[arg(long)]
        url: String,
        /// Version, unless it is in the name RadioPyra-<version>-setup.exe.
        #[arg(long)]
        version: Option<String>,
        /// Download page for people.
        #[arg(long, default_value = "https://radiopyra.com")]
        page: String,
        /// Text files with what is new, in Polish and English.
        #[arg(long)]
        notes_pl: PathBuf,
        #[arg(long)]
        notes_en: PathBuf,
        /// Release date (YYYY-MM-DD).
        #[arg(long)]
        date: String,
        #[arg(long, default_value = "latest.json")]
        out: PathBuf,
        #[arg(long)]
        secret_key: Option<PathBuf>,
    },
    /// Sign a program release manifest (latest.json -> latest.json.sig).
    /// Use the home key: the apps trust only it for program releases.
    SignApp {
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        secret_key: PathBuf,
    },
    /// Run the app's update flow: check, download, verify, install.
    Update {
        #[arg(long)]
        manifest_url: String,
        #[arg(long)]
        public_key: PathBuf,
        #[arg(long)]
        dir: PathBuf,
    },
}

fn sign_app(manifest: &std::path::Path, secret_key: &std::path::Path) -> Result<()> {
    let sk = package::parse_secret(&fs::read_to_string(secret_key).context("reading secret key")?)?;
    let bytes = fs::read(manifest).context("reading manifest")?;
    // must be valid JSON with a version, or apps would reject it
    let json: serde_json::Value = serde_json::from_slice(&bytes).context("manifest is not JSON")?;
    let Some(version) = json["version"].as_str() else {
        bail!("manifest has no \"version\"");
    };
    let mut sig_path = manifest.as_os_str().to_owned();
    sig_path.push(".sig");
    fs::write(&sig_path, package::sign_app_manifest(&bytes, &sk))?;
    println!("signed {version}: {}", PathBuf::from(sig_path).display());
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Keygen {
            secret_out,
            public_out,
        } => keygen(&secret_out, &public_out),
        Cmd::Fetch { out } => {
            let t = Instant::now();
            let json = build::fetch_radio_browser()?;
            fs::write(&out, &json)?;
            println!(
                "downloaded {:.1} MB in {:.1} s → {}",
                mb(json.len() as u64),
                t.elapsed().as_secs_f64(),
                out.display()
            );
            Ok(())
        }
        Cmd::Build { input, fetch, out } => cmd_build(input.as_deref(), fetch, &out),
        Cmd::SignApp {
            manifest,
            secret_key,
        } => sign_app(&manifest, &secret_key),
        Cmd::Announce {
            setup,
            url,
            version,
            page,
            notes_pl,
            notes_en,
            date,
            out,
            secret_key,
        } => {
            let name = setup
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            let version = version
                .or_else(|| {
                    let v = name
                        .strip_prefix("RadioPyra-")?
                        .strip_suffix("-setup.exe")?;
                    Some(v.to_string())
                })
                .context("give --version: it is not in the installer's name")?;
            // development builds accept a local server, for trying it out
            if !url.starts_with("https://") && !url.starts_with("http://127.0.0.1") {
                bail!("--url must be an https address");
            }
            let (size, sha256) = package::sha256_file(&setup).context("reading the installer")?;
            let read = |p: &PathBuf| -> Result<String> {
                let text = fs::read_to_string(p).with_context(|| p.display().to_string())?;
                let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
                Ok(text.trim().to_string())
            };
            let manifest = serde_json::json!({
                "version": version,
                "date": date,
                "page": page,
                "notes": { "pl": read(&notes_pl)?, "en": read(&notes_en)? },
                "windows": { "url": url, "sha256": sha256, "size": size },
            });
            fs::write(&out, serde_json::to_vec_pretty(&manifest)?)?;
            println!(
                "{}: RadioPyra {version}, installer {:.2} MB",
                out.display(),
                mb(size)
            );
            match secret_key {
                Some(key) => sign_app(&out, &key),
                None => {
                    println!("not signed yet: run sign-app with the home key");
                    Ok(())
                }
            }
        }
        Cmd::Pack {
            db,
            secret_key,
            out_dir,
            keep,
        } => {
            let sk = package::parse_secret(
                &fs::read_to_string(&secret_key).context("reading secret key")?,
            )?;
            let t = Instant::now();
            let p = package::pack(&db, &out_dir, &sk, keep)?;
            println!(
                "packed {} stations, {:.2} MB → {:.2} MB zstd in {:.1} s\n  {}\n  {}",
                p.manifest.stations,
                mb(p.manifest.db_size),
                mb(p.manifest.size),
                t.elapsed().as_secs_f64(),
                p.file_path.display(),
                p.manifest_path.display()
            );
            Ok(())
        }
        Cmd::Verify { dir, public_key } => {
            let pk = package::parse_public(&fs::read_to_string(&public_key)?)?;
            let bytes = fs::read(dir.join("manifest.json"))?;
            let sig = fs::read_to_string(dir.join("manifest.json.sig"))?;
            let m = package::verify_manifest(&bytes, &sig, &[pk])?;
            let (size, sha) = package::sha256_file(&dir.join(&m.file))?;
            if size != m.size || sha != m.sha256 {
                bail!("{} does not match the manifest", m.file);
            }
            println!(
                "OK: signature valid, {} matches (version {}, {} stations)",
                m.file, m.version, m.stations
            );
            Ok(())
        }
        Cmd::Search {
            db,
            country,
            tag,
            limit,
            text,
        } => search(&db, &text, country, tag, limit),
        Cmd::Stats { db } => stats(&db),
        Cmd::Update {
            manifest_url,
            public_key,
            dir,
        } => {
            let pk = package::parse_public(&fs::read_to_string(&public_key)?)?;
            let cfg = update::UpdateConfig {
                manifest_url,
                trusted_keys: vec![pk],
                dir: dir.clone(),
            };
            println!(
                "installed version: {}",
                update::installed_version(&dir).unwrap_or_else(|| "none".into())
            );
            let t = Instant::now();
            match update::check_and_download(&cfg, None)? {
                update::UpdateOutcome::UpToDate { version } => println!("up to date ({version})"),
                update::UpdateOutcome::Downloaded {
                    version,
                    stations,
                    path,
                } => {
                    println!(
                        "downloaded and verified {version} ({stations} stations) in {:.1} s → {}",
                        t.elapsed().as_secs_f64(),
                        path.display()
                    );
                    let installed = update::install_pending(&dir)?;
                    println!("installed: {installed}");
                }
            }
            Ok(())
        }
    }
}

fn mb(b: u64) -> f64 {
    b as f64 / 1_048_576.0
}

fn keygen(secret_out: &Path, public_out: &Path) -> Result<()> {
    if secret_out.exists() || public_out.exists() {
        bail!("refusing to overwrite an existing key file");
    }
    let kp = package::generate_keypair()?;
    if let Some(p) = secret_out.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(secret_out, &kp.secret_hex)?;
    fs::write(public_out, &kp.public_hex)?;
    println!(
        "secret key → {} (keep private, back it up)",
        secret_out.display()
    );
    println!("public key → {}\n{}", public_out.display(), kp.public_hex);
    Ok(())
}

fn cmd_build(input: Option<&Path>, fetch: bool, out: &Path) -> Result<()> {
    let t = Instant::now();
    let json = match (input, fetch) {
        (Some(p), false) => fs::read(p).with_context(|| format!("reading {}", p.display()))?,
        (None, true) => build::fetch_radio_browser()?,
        _ => bail!("use either --input FILE or --fetch"),
    };
    let raw = build::parse_radio_browser(&json)?;
    let (stations, rep) = build::clean(raw);
    println!(
        "input {}  broken {}  invalid {}  video {}  duplicates {}  → kept {}",
        rep.input, rep.broken, rep.invalid, rep.video, rep.duplicates, rep.kept
    );
    let info = build::write_db(
        out,
        &stations,
        &format!("{} records from Radio-Browser", rep.input),
    )?;
    let size = fs::metadata(out)?.len();
    println!(
        "wrote {} ({} stations, {:.1} MB, version {}) in {:.1} s",
        out.display(),
        info.stations,
        mb(size),
        info.generated_at,
        t.elapsed().as_secs_f64()
    );
    Ok(())
}

fn search(
    db: &Path,
    text: &str,
    country: Option<String>,
    tag: Option<String>,
    limit: usize,
) -> Result<()> {
    let t0 = Instant::now();
    let db = StationDb::open(db)?;
    let open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let q = SearchQuery {
        text: text.into(),
        country,
        tag,
        limit,
        ..Default::default()
    };
    let t = Instant::now();
    let rows = db.search(&q)?;
    let search_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let total = db.count(&q)?;
    let count_ms = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{total} stations found (open {open_ms:.1} ms, search {search_ms:.1} ms, count {count_ms:.1} ms)"
    );
    for s in rows {
        println!(
            "  {:<40.40} {:<3} {:<5} {:>4} {:<30.30} {}",
            s.name,
            s.countrycode,
            s.codec.as_deref().unwrap_or("?"),
            s.bitrate.map(|b| b.to_string()).unwrap_or_default(),
            s.tags,
            s.url
        );
    }
    Ok(())
}

fn stats(db: &Path) -> Result<()> {
    let db = StationDb::open(db)?;
    println!(
        "version {}  stations {}",
        db.version()?,
        db.station_count()?
    );
    for (kind, name) in [
        (FacetKind::Country, "countries"),
        (FacetKind::Codec, "codecs"),
        (FacetKind::Tag, "tags"),
        (FacetKind::Language, "languages"),
    ] {
        let f = db.facets(kind, 12)?;
        let list: Vec<String> = f
            .iter()
            .map(|f| format!("{} {}", f.label, f.count))
            .collect();
        println!("top {name}: {}", list.join(", "));
    }
    Ok(())
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine catalog: which engine versions the launcher can install, with every file's size and
//! SHA-256, so a new engine needs no new launcher.
//!
//! Two sources, the same format (`catalog/embedded.json` is a catalog like the published one):
//! - the one inside this program (always there; pinned: its entries can never be replaced), and
//! - `catalog.json`, the attachment of the GTAHub release tagged [`RELEASE_TAG`] of the official
//!   repository, taken only when its SHA-256 matches the one GTAHub gives for it (the attachment's
//!   own `sha256:<hex>`, else the release's `catalog.json.sha256`, the way a launcher update is
//!   checked). A remote entry for a tag the embedded catalog has is ignored.
//!
//! Any failure (network, GTAHub's API, hash, format) leaves the embedded catalog: an install never
//! needs the remote one. The catalog only names files of this repository's releases (the URL of a
//! part is derived here, never read from the catalog) and each part is checked against its size
//! and SHA-256 before the whole ZIP is checked against its own ([`PartVerifier`]).

use crate::{GhAsset, GhRelease};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::{OnceLock, RwLock};

/// The release whose `catalog.json` is the published catalog.
pub const RELEASE_TAG: &str = "engine-catalog";
pub const FILE: &str = "catalog.json";
pub const SIDECAR: &str = "catalog.json.sha256";
/// The format this launcher reads. A catalog of a newer format is ignored (the embedded one stays).
pub const SCHEMA: u32 = 1;
/// No catalog is near this big.
pub const MAX_BYTES: u64 = 256 << 10;
const MAX_PARTS: usize = 32;
const MAX_ZIP: u64 = 4 << 30;
const MAX_RUNTIME_FILES: usize = 96;

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Default)]
pub struct Notes {
    #[serde(default)]
    pub es: String,
    #[serde(default)]
    pub en: String,
}

/// A library of the package (relative path inside the version's folder) and its SHA-256: what a
/// repair checks and restores from the package's own ZIP.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct RuntimeFile {
    pub path: String,
    pub sha256: String,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Engine {
    pub tag: String,
    pub name: String,
    /// `YYYY-MM-DD` (or a full date-time).
    #[serde(default)]
    pub published: String,
    pub zip_name: String,
    pub zip_sha256: String,
    pub zip_size: u64,
    pub parts: Vec<Part>,
    #[serde(default)]
    pub notes: Notes,
    /// The first start of this version makes its shaders again (its pipelines differ from the
    /// previous version's): the update notice says so. Informational.
    #[serde(default)]
    pub reprepare: bool,
    /// The oldest launcher that can install it (`x.y.z`); empty: any.
    #[serde(default)]
    pub min_launcher: String,
    /// What a repair checks (empty: the launcher's own list for V2.2 and later).
    #[serde(default)]
    pub runtime_files: Vec<RuntimeFile>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Catalog {
    pub schema: u32,
    #[serde(default)]
    pub generated: String,
    pub engines: Vec<Engine>,
}

/// How far a tag is from a stable release.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Channel {
    Test,
    Candidate,
    Stable,
}

/// `v2.5.0` stable, `v2.5.0-rc1` candidate, anything else after a dash a test.
pub fn channel_of(tag: &str) -> Channel {
    match tag.split_once('-') {
        None => Channel::Stable,
        Some((_, pre)) if pre.to_ascii_lowercase().starts_with("rc") => Channel::Candidate,
        Some(_) => Channel::Test,
    }
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 120 && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        && !s.starts_with('.')
}

/// `x.y.z` of a launcher version; `None` for anything else.
pub fn launcher_triplet(v: &str) -> Option<(u32, u32, u32)> {
    let mut it = v.split('.').map(|p| (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<u32>().ok()).flatten());
    let t = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(t)
}

fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 160
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path.split('/').all(|c| !c.is_empty() && c != "." && c != ".." && c.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b' ')))
}

impl Engine {
    /// The checks every entry passes before anything is downloaded for it.
    fn validate(&self) -> Result<(), String> {
        let bad = |what: &str| Err(format!("catalog entry {}: {what}", self.tag));
        if !crate::valid_tag(&self.tag) {
            return Err(format!("catalog entry with an invalid tag: {}", self.tag.chars().take(40).collect::<String>()));
        }
        if self.name.is_empty() || self.name.chars().count() > 80 || self.name.chars().any(char::is_control) {
            return bad("invalid name");
        }
        if self.published.chars().count() > 40 || self.published.chars().any(char::is_control) {
            return bad("invalid date");
        }
        if !safe_name(&self.zip_name) || !self.zip_name.ends_with(".zip") {
            return bad("invalid ZIP name");
        }
        if !is_hex64(&self.zip_sha256) {
            return bad("invalid ZIP SHA-256");
        }
        if self.zip_size == 0 || self.zip_size > MAX_ZIP {
            return bad("invalid ZIP size");
        }
        if self.parts.is_empty() || self.parts.len() > MAX_PARTS {
            return bad("invalid number of parts");
        }
        let mut total = 0u64;
        for (i, p) in self.parts.iter().enumerate() {
            // `<zip>.001`, `<zip>.002`...: nothing else is a part of this ZIP.
            if p.name != format!("{}.{:03}", self.zip_name, i + 1) {
                return bad("parts out of order or misnamed");
            }
            if p.size == 0 || !is_hex64(&p.sha256) {
                return bad("invalid part");
            }
            total = total.saturating_add(p.size);
        }
        if total != self.zip_size {
            return bad("the parts do not add up to the ZIP size");
        }
        if self.notes.es.chars().count() > 700 || self.notes.en.chars().count() > 700 {
            return bad("notes too long");
        }
        if !self.min_launcher.is_empty() && launcher_triplet(&self.min_launcher).is_none() {
            return bad("invalid minimum launcher");
        }
        if self.runtime_files.len() > MAX_RUNTIME_FILES {
            return bad("too many runtime files");
        }
        let mut seen = std::collections::BTreeSet::new();
        for f in &self.runtime_files {
            if !safe_relative(&f.path) || !is_hex64(&f.sha256) || !seen.insert(f.path.to_ascii_lowercase()) {
                return bad("invalid runtime file");
            }
        }
        Ok(())
    }

    /// Where a part is downloaded from: always this repository's release of the tag.
    pub fn part_url(&self, part: &Part) -> String {
        format!("{}/releases/download/{}/{}", crate::GTAHUB, self.tag, part.name)
    }

    pub fn channel(&self) -> Channel {
        channel_of(&self.tag)
    }

    pub fn note(&self, lang: &str) -> &str {
        let n = if lang == "en" { &self.notes.en } else { &self.notes.es };
        if n.is_empty() { if lang == "en" { &self.notes.es } else { &self.notes.en } } else { n }
    }

    /// Whether a launcher of version `launcher` ("1.8.0") may install it.
    pub fn launcher_ok(&self, launcher: &str) -> bool {
        match (launcher_triplet(&self.min_launcher), launcher_triplet(launcher)) {
            (None, _) => true,
            (Some(min), Some(mine)) => mine >= min,
            (Some(_), None) => false,
        }
    }
}

impl Catalog {
    /// A catalog from its bytes: size, format and every entry checked, tags unique.
    pub fn parse(bytes: &[u8]) -> Result<Catalog, String> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err("catalog too big".into());
        }
        let catalog: Catalog = serde_json::from_slice(bytes).map_err(|e| format!("catalog: {e}"))?;
        if catalog.schema != SCHEMA {
            return Err(format!("catalog format {} is not the one this launcher reads ({SCHEMA})", catalog.schema));
        }
        if catalog.engines.len() > 200 {
            return Err("catalog with too many versions".into());
        }
        let mut tags = std::collections::BTreeSet::new();
        for e in &catalog.engines {
            e.validate()?;
            if !tags.insert(e.tag.clone()) {
                return Err(format!("catalog lists {} twice", e.tag));
            }
        }
        Ok(catalog)
    }
}

/// The catalog inside the program: `catalog/embedded.json` (written by `scripts/GEN_CATALOG.ps1`).
fn embedded() -> &'static [Engine] {
    static EMBEDDED: OnceLock<Vec<Engine>> = OnceLock::new();
    EMBEDDED.get_or_init(|| Catalog::parse(include_str!("../catalog/embedded.json").as_bytes()).map(|c| c.engines).unwrap_or_default())
}

/// The verified remote catalog's entries, once fetched.
fn remote_slot() -> &'static RwLock<Vec<Engine>> {
    static REMOTE: OnceLock<RwLock<Vec<Engine>>> = OnceLock::new();
    REMOTE.get_or_init(|| RwLock::new(Vec::new()))
}

/// Embedded entries first (they win), then the remote ones of other tags; newest first.
pub fn merge(embedded: &[Engine], remote: &[Engine]) -> Vec<Engine> {
    let mut out: Vec<Engine> = embedded.to_vec();
    for e in remote {
        if !out.iter().any(|x| x.tag == e.tag) {
            out.push(e.clone());
        }
    }
    out.sort_by(|a, b| crate::version_key(&b.tag).cmp(&crate::version_key(&a.tag)));
    out
}

/// Every version the launcher can install now, newest first.
pub fn engines() -> Vec<Engine> {
    let remote = remote_slot().read().map(|r| r.clone()).unwrap_or_default();
    merge(embedded(), &remote)
}

pub fn entry(tag: &str) -> Option<Engine> {
    engines().into_iter().find(|e| e.tag == tag)
}

/// Which libraries of the package a repair checks: the entry's own list when it has one, else
/// the launcher's (`providers::v22_pins`).
pub fn base_pins(engine: &Engine) -> Option<Vec<(String, String)>> {
    (!engine.runtime_files.is_empty()).then(|| engine.runtime_files.iter().map(|f| (f.path.clone(), f.sha256.clone())).collect())
}

// ---------------------------------------------------------------------------------------------
// The published catalog.

/// Where the SHA-256 of the attachment comes from.
#[derive(Debug, PartialEq)]
pub enum Expected<'a> {
    Digest(String),
    Sidecar(&'a GhAsset),
}

/// The attachment of the catalog release that may be downloaded and where its hash comes from:
/// the right release, not a draft, the exact file name once, from this repository, of a sane
/// size, with GTAHub's `sha256:` digest or else the exact sidecar file.
pub fn plan(release: &GhRelease) -> Result<(&GhAsset, Expected<'_>), String> {
    if release.tag_name != RELEASE_TAG || release.draft {
        return Err("not the catalog release".into());
    }
    let exact = |name: &str| -> Result<&GhAsset, String> {
        let mut found = release.assets.iter().filter(|a| a.name == name);
        let asset = found.next().ok_or_else(|| format!("the catalog release has no {name}"))?;
        let url = format!("{}/releases/download/{RELEASE_TAG}/{name}", crate::GTAHUB);
        if found.next().is_some() || asset.browser_download_url != url {
            return Err(format!("unexpected {name}"));
        }
        Ok(asset)
    };
    let file = exact(FILE)?;
    if file.size == 0 || file.size > MAX_BYTES {
        return Err("the catalog has an unexpected size".into());
    }
    let expected = match file.digest.as_deref().filter(|d| !d.is_empty()) {
        Some(d) => Expected::Digest(crate::selfupdate::sha_of(d).ok_or("GTAHub gave an invalid digest for the catalog")?),
        None => {
            let side = exact(SIDECAR)?;
            if !(64..=128).contains(&side.size) {
                return Err("the catalog's SHA-256 file has an unexpected size".into());
            }
            Expected::Sidecar(side)
        }
    };
    Ok((file, expected))
}

/// The hash in a `catalog.json.sha256`: `<64 hex>` and optionally `  catalog.json`, one line.
pub fn sidecar_hash(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > 128 || !bytes.is_ascii() {
        return Err("invalid catalog SHA-256 file".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let line = text.strip_suffix("\r\n").or_else(|| text.strip_suffix('\n')).unwrap_or(text);
    let (hex, rest) = line.split_at(line.len().min(64));
    if !is_hex64(&hex.to_ascii_lowercase()) || !(rest.is_empty() || rest == format!("  {FILE}") || rest == format!(" *{FILE}")) {
        return Err("invalid catalog SHA-256 file".into());
    }
    Ok(hex.to_ascii_lowercase())
}

/// The catalog's bytes against the hash GTAHub gave: nothing is parsed before they match.
pub fn verify(bytes: &[u8], expected_sha: &str, expected_size: u64) -> Result<Catalog, String> {
    if bytes.len() as u64 != expected_size {
        return Err("the catalog has an unexpected size".into());
    }
    if hex::encode(Sha256::digest(bytes)) != expected_sha {
        return Err("the catalog does not match its SHA-256".into());
    }
    Catalog::parse(bytes)
}

async fn get_small(client: &reqwest::Client, asset: &GhAsset) -> Result<Vec<u8>, String> {
    let mut response = client
        .get(&asset.browser_download_url)
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::with_capacity(asset.size as usize);
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > asset.size as usize {
            return Err(format!("oversized {}", asset.name));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Fetches and verifies the published catalog (without keeping it).
pub async fn fetch() -> Result<Vec<Engine>, String> {
    let client = crate::project_client()?;
    let url = format!("https://git.gtahub.st/api/v1/repos/{}/releases/tags/{RELEASE_TAG}", crate::REPO);
    let release: GhRelease = client
        .get(url)
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let (file, expected) = plan(&release)?;
    let sha = match expected {
        Expected::Digest(sha) => sha,
        Expected::Sidecar(side) => sidecar_hash(&get_small(&client, side).await?)?,
    };
    let bytes = get_small(&client, file).await?;
    Ok(verify(&bytes, &sha, file.size)?.engines)
}

/// Where the engines of [`engines`] come from.
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Remote,
    Embedded,
}

/// How long a fetched answer (good or bad) is reused: the page asks several times a minute.
const REUSE: std::time::Duration = std::time::Duration::from_secs(120);

fn last_slot() -> &'static std::sync::Mutex<Option<(std::time::Instant, Source)>> {
    static LAST: OnceLock<std::sync::Mutex<Option<(std::time::Instant, Source)>>> = OnceLock::new();
    LAST.get_or_init(|| std::sync::Mutex::new(None))
}

/// [`refresh_now`], unless it was done less than two minutes ago.
pub async fn refresh() -> Source {
    if let Some((at, source)) = last_slot().lock().ok().and_then(|l| *l) {
        if at.elapsed() < REUSE {
            return source;
        }
    }
    refresh_now().await
}

/// Fetches the published catalog; on any failure the embedded one stays (and what an earlier fetch
/// kept). Never an error: an install does not depend on it.
pub async fn refresh_now() -> Source {
    let source = fetch_into_slot().await;
    if let Ok(mut last) = last_slot().lock() {
        *last = Some((std::time::Instant::now(), source));
    }
    source
}

async fn fetch_into_slot() -> Source {
    match fetch().await {
        Ok(engines) => {
            if let Ok(mut slot) = remote_slot().write() {
                *slot = engines;
            }
            Source::Remote
        }
        Err(e) => {
            eprintln!("engine catalog: {e}; using the one inside the launcher");
            if remote_slot().read().is_ok_and(|r| !r.is_empty()) { Source::Remote } else { Source::Embedded }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Download checks.

/// Checks the parts of an engine ZIP as they arrive: each one's size and SHA-256, then the whole
/// ZIP's SHA-256. Nothing but a complete, exact download passes.
pub struct PartVerifier<'a> {
    engine: &'a Engine,
    part: usize,
    received: u64,
    part_hash: Sha256,
    zip_hash: Sha256,
}

impl<'a> PartVerifier<'a> {
    pub fn new(engine: &'a Engine) -> Self {
        PartVerifier { engine, part: 0, received: 0, part_hash: Sha256::new(), zip_hash: Sha256::new() }
    }

    /// The part being received.
    pub fn current(&self) -> Option<&'a Part> {
        self.engine.parts.get(self.part)
    }

    /// More bytes of the current part; an error when it would be bigger than the catalog says.
    pub fn feed(&mut self, chunk: &[u8]) -> Result<(), String> {
        let part = self.current().ok_or("more data than the catalog lists")?;
        self.received += chunk.len() as u64;
        if self.received > part.size {
            return Err(format!("Oversized {}", part.name));
        }
        self.part_hash.update(chunk);
        self.zip_hash.update(chunk);
        Ok(())
    }

    /// The current part is complete: its size and SHA-256 must be the catalog's.
    pub fn end_part(&mut self) -> Result<(), String> {
        let part = self.current().ok_or("more data than the catalog lists")?;
        if self.received != part.size {
            return Err(format!("Incomplete {}", part.name));
        }
        let got = hex::encode(std::mem::take(&mut self.part_hash).finalize());
        if got != part.sha256 {
            return Err(format!("SHA-256 mismatch in {}", part.name));
        }
        self.part += 1;
        self.received = 0;
        Ok(())
    }

    /// All parts received: the ZIP they make must be the catalog's.
    pub fn finish(self) -> Result<(), String> {
        if self.part != self.engine.parts.len() {
            return Err("missing parts".into());
        }
        if hex::encode(self.zip_hash.finalize()) != self.engine.zip_sha256 {
            return Err(format!("{} SHA-256 mismatch", self.engine.tag));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// Updates.

/// What the update notice shows.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Update {
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub size: u64,
    pub published: String,
    /// "stable", "candidate" or "test".
    pub channel: &'static str,
    /// The first start of the new version makes its shaders again.
    pub reprepare: bool,
    /// The launcher must be updated first (the version asks for a newer one).
    pub launcher_too_old: bool,
    /// The version the update starts from (empty: none installed).
    pub from: String,
}

pub fn channel_name(c: Channel) -> &'static str {
    match c {
        Channel::Stable => "stable",
        Channel::Candidate => "candidate",
        Channel::Test => "test",
    }
}

/// The version to offer over `current` (what the player plays), if any: newer than it, not
/// installed already, and of a channel the player follows: a stable version follows stable
/// releases only, a release candidate also candidates, a test everything. `None` while nothing is
/// installed (the first install is the player's own choice).
pub fn update_for(engines: &[Engine], installed: &[String], current: &str, launcher: &str, lang: &str) -> Option<Update> {
    if current.is_empty() || !installed.iter().any(|t| t == current) {
        return None;
    }
    let follows = channel_of(current);
    let key = crate::version_key(current);
    let best = engines
        .iter()
        .filter(|e| e.channel() >= follows && crate::version_key(&e.tag) > key && !installed.contains(&e.tag))
        .max_by_key(|e| crate::version_key(&e.tag))?;
    Some(Update {
        tag: best.tag.clone(),
        name: best.name.clone(),
        notes: best.note(lang).to_string(),
        size: best.zip_size,
        published: best.published.clone(),
        channel: channel_name(best.channel()),
        reprepare: best.reprepare,
        launcher_too_old: !best.launcher_ok(launcher),
        from: current.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_of(n: u8) -> String {
        format!("{n:02x}").repeat(32)
    }

    fn engine(tag: &str) -> Engine {
        let zip_name = format!("victory-bogdy-{tag}-windows-x64-x86-64-v3.zip");
        Engine {
            tag: tag.into(),
            name: format!("VIctory Bogdy {tag}"),
            published: "2026-12-16".into(),
            parts: vec![
                Part { name: format!("{zip_name}.001"), size: 10, sha256: hex_of(1) },
                Part { name: format!("{zip_name}.002"), size: 5, sha256: hex_of(2) },
            ],
            zip_name,
            zip_sha256: hex_of(9),
            zip_size: 15,
            notes: Notes { es: "notas".into(), en: "notes".into() },
            reprepare: false,
            min_launcher: String::new(),
            runtime_files: Vec::new(),
        }
    }

    fn catalog_bytes(engines: &[Engine]) -> Vec<u8> {
        serde_json::to_vec(&Catalog { schema: SCHEMA, generated: String::new(), engines: engines.to_vec() }).unwrap()
    }

    #[test]
    fn the_embedded_catalog_is_valid_and_has_v240_with_its_real_numbers() {
        let parsed = Catalog::parse(include_str!("../catalog/embedded.json").as_bytes()).expect("embedded catalog");
        let e = parsed.engines.iter().find(|e| e.tag == "v2.4.0").expect("V2.4.0 in the embedded catalog");
        assert_eq!(e.zip_sha256, "b02963f4b084e674087864ac97f774028cc7dbe97bbffaa8ea0151ea9048b840");
        assert_eq!(e.zip_name, "victory-bogdy-v2.4.0-windows-x64-x86-64-v3.zip");
        assert_eq!(e.parts.iter().map(|p| p.size).collect::<Vec<_>>(), [50331648, 50331648, 50331648, 7765748]);
        assert_eq!(e.zip_size, 158760692);
        assert_eq!(embedded().len(), parsed.engines.len());
        // A catalog never carries a URL: the launcher builds it.
        assert_eq!(e.part_url(&e.parts[0]), format!("{}/releases/download/v2.4.0/{}", crate::GTAHUB, e.parts[0].name));
    }

    #[test]
    fn the_embedded_catalog_keeps_v240_and_lists_v250_as_the_newest_stable() {
        let parsed = Catalog::parse(include_str!("../catalog/embedded.json").as_bytes()).expect("embedded catalog");
        let tags: Vec<&str> = parsed.engines.iter().map(|e| e.tag.as_str()).collect();
        assert_eq!(tags, ["v2.4.0", "v2.5.0"]);
        let new = parsed.engines.iter().find(|e| e.tag == "v2.5.0").unwrap();
        assert_eq!(new.zip_name, "victory-bogdy-v2.5.0-windows-x64-x86-64-v3.zip");
        assert_eq!(new.zip_sha256, "1e9e7215a0d37959cd84415e6ef56d261ca849b9901ab50b2125608f24627c70");
        assert_eq!(new.zip_size, 158948732);
        assert_eq!(new.parts.iter().map(|p| p.size).sum::<u64>(), new.zip_size);
        assert!(new.reprepare && new.min_launcher == "1.8.0" && new.channel() == Channel::Stable);
        assert_eq!(new.runtime_files.len(), 8);
        // Both are offered, newest first, and V2.4.0 is the one a player can go back to.
        let merged = merge(&parsed.engines, &[]);
        assert_eq!(merged.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), ["v2.5.0", "v2.4.0"]);
        let u = update_for(&merged, &["v2.4.0".to_string()], "v2.4.0", "1.8.0", "en").unwrap();
        assert_eq!(u.tag, "v2.5.0");
    }

    #[test]
    fn a_good_catalog_parses_and_a_tampered_one_does_not() {
        assert!(Catalog::parse(&catalog_bytes(&[engine("v2.5.0"), engine("v2.4.0")])).is_ok());
        let ok = engine("v2.5.0");
        let mut cases: Vec<(&str, Engine)> = Vec::new();
        let mut e = ok.clone();
        e.tag = "latest".into();
        cases.push(("unknown tag format", e));
        let mut e = ok.clone();
        e.tag = "v2.5.0/../x".into();
        cases.push(("path in the tag", e));
        let mut e = ok.clone();
        e.zip_sha256 = "zz".repeat(32);
        cases.push(("bad zip hash", e));
        let mut e = ok.clone();
        e.zip_sha256 = "AB".repeat(32);
        cases.push(("upper-case hash", e));
        let mut e = ok.clone();
        e.parts[1].size = 6;
        cases.push(("parts that do not add up", e));
        let mut e = ok.clone();
        e.parts.swap(0, 1);
        cases.push(("parts out of order", e));
        let mut e = ok.clone();
        e.parts[0].name = "other.zip.001".into();
        cases.push(("foreign part name", e));
        let mut e = ok.clone();
        e.parts.clear();
        cases.push(("no parts", e));
        let mut e = ok.clone();
        e.zip_name = "..\\evil.zip".into();
        cases.push(("path in the zip name", e));
        let mut e = ok.clone();
        e.min_launcher = "1.x".into();
        cases.push(("bad minimum launcher", e));
        let mut e = ok.clone();
        e.runtime_files = vec![RuntimeFile { path: "../x.dll".into(), sha256: hex_of(3) }];
        cases.push(("runtime path out of the folder", e));
        let mut e = ok.clone();
        e.runtime_files = vec![RuntimeFile { path: "C:/x.dll".into(), sha256: hex_of(3) }];
        cases.push(("absolute runtime path", e));
        let mut e = ok.clone();
        e.zip_size = MAX_ZIP + 1;
        e.parts = vec![Part { name: format!("{}.001", e.zip_name), size: MAX_ZIP + 1, sha256: hex_of(1) }];
        cases.push(("absurd size", e));
        for (what, e) in cases {
            assert!(Catalog::parse(&catalog_bytes(&[e])).is_err(), "{what} must be refused");
        }
        assert!(Catalog::parse(&catalog_bytes(&[ok.clone(), ok])).is_err(), "a tag twice");
        assert!(Catalog::parse(b"{not json").is_err());
        let newer = serde_json::to_vec(&Catalog { schema: SCHEMA + 1, generated: String::new(), engines: vec![] }).unwrap();
        assert!(Catalog::parse(&newer).is_err(), "a newer format is left to a newer launcher");
        assert!(Catalog::parse(&vec![b' '; MAX_BYTES as usize + 1]).is_err());
    }

    #[test]
    fn the_embedded_entry_wins_and_the_list_is_newest_first() {
        let mut forged = engine("v2.4.0");
        forged.zip_sha256 = hex_of(7);
        let merged = merge(&[engine("v2.4.0")], &[forged, engine("v2.5.0-test1"), engine("v2.5.0"), engine("v2.5.0-rc1")]);
        assert_eq!(merged.iter().map(|e| e.tag.as_str()).collect::<Vec<_>>(), ["v2.5.0", "v2.5.0-rc1", "v2.5.0-test1", "v2.4.0"]);
        assert_eq!(merged.last().unwrap().zip_sha256, hex_of(9), "a remote entry never replaces a pinned one");
    }

    #[test]
    fn test_candidate_and_stable_tags_sort_in_that_order() {
        use crate::version_key as k;
        assert!(k("v2.5.0-test1") < k("v2.5.0-test2"));
        assert!(k("v2.5.0-test9") < k("v2.5.0-test10"));
        assert!(k("v2.5.0-test9") < k("v2.5.0-rc1"), "rc1 is after any test");
        assert!(k("v2.5.0-rc1") < k("v2.5.0-rc2"));
        assert!(k("v2.5.0-rc2") < k("v2.5.0"));
        assert!(k("v2.4.0") < k("v2.5.0-test1"));
        assert!(k("v2.4.0-test4") < k("v2.4.0"));
        assert!(k("v2.4.9") < k("v2.5.0-test1"));
        assert!(k("v0.2.0-beta.9") < k("v0.2.0-beta.11"));
        assert_eq!(channel_of("v2.5.0"), Channel::Stable);
        assert_eq!(channel_of("v2.5.0-rc1"), Channel::Candidate);
        assert_eq!(channel_of("v2.5.0-test1"), Channel::Test);
        assert!(Channel::Test < Channel::Candidate && Channel::Candidate < Channel::Stable);
    }

    fn release(tag: &str, assets: Vec<GhAsset>) -> GhRelease {
        GhRelease { tag_name: tag.into(), name: None, prerelease: false, draft: false, published_at: None, body: None, html_url: String::new(), assets }
    }
    fn asset(name: &str, size: u64, digest: Option<String>) -> GhAsset {
        GhAsset { name: name.into(), size, digest, browser_download_url: format!("{}/releases/download/{RELEASE_TAG}/{name}", crate::GTAHUB) }
    }

    #[test]
    fn only_the_exact_catalog_attachment_with_a_hash_is_taken() {
        let digest = Some(format!("sha256:{}", hex_of(5)));
        let good = release(RELEASE_TAG, vec![asset(FILE, 900, digest.clone())]);
        let (file, expected) = plan(&good).unwrap();
        assert_eq!((file.name.as_str(), expected), (FILE, Expected::Digest(hex_of(5))));
        // Without GTAHub's digest the sidecar is the source; with neither there is nothing to trust.
        let sidecar = release(RELEASE_TAG, vec![asset(FILE, 900, None), asset(SIDECAR, 78, None)]);
        assert!(matches!(plan(&sidecar).unwrap().1, Expected::Sidecar(_)));
        assert!(plan(&release(RELEASE_TAG, vec![asset(FILE, 900, None)])).is_err(), "no hash");
        assert!(plan(&release(RELEASE_TAG, vec![asset(FILE, 900, Some("sha256:bad".into()))])).is_err(), "bad digest");
        assert!(plan(&release("v2.4.0", vec![asset(FILE, 900, digest.clone())])).is_err(), "another release");
        let mut draft = good.clone_for_test();
        draft.draft = true;
        assert!(plan(&draft).is_err());
        assert!(plan(&release(RELEASE_TAG, vec![asset(FILE, MAX_BYTES + 1, digest.clone())])).is_err(), "too big");
        assert!(plan(&release(RELEASE_TAG, vec![asset(FILE, 0, digest.clone())])).is_err(), "empty");
        let mut moved = good.clone_for_test();
        moved.assets[0].browser_download_url = "https://example.invalid/catalog.json".into();
        assert!(plan(&moved).is_err(), "a file from elsewhere");
        let twice = release(RELEASE_TAG, vec![asset(FILE, 900, digest.clone()), asset(FILE, 900, digest)]);
        assert!(plan(&twice).is_err(), "two catalogs");
    }

    #[test]
    fn the_catalog_is_not_read_unless_its_sha256_matches() {
        let bytes = catalog_bytes(&[engine("v2.5.0")]);
        let sha = hex::encode(Sha256::digest(&bytes));
        assert!(verify(&bytes, &sha, bytes.len() as u64).is_ok());
        // A hash that is not the file's (a catalog changed after GTAHub hashed it).
        assert!(verify(&bytes, &hex_of(1), bytes.len() as u64).is_err());
        // A truncated or extended download.
        assert!(verify(&bytes[..bytes.len() - 1], &sha, bytes.len() as u64).is_err());
        let mut longer = bytes.clone();
        longer.push(b' ');
        assert!(verify(&longer, &sha, bytes.len() as u64).is_err());
        // A matching hash is not enough when the content is not a valid catalog.
        let junk = b"[]".to_vec();
        assert!(verify(&junk, &hex::encode(Sha256::digest(&junk)), 2).is_err());
    }

    #[test]
    fn the_sidecar_is_one_exact_record() {
        let h = hex_of(0xab);
        for ok in [h.clone(), format!("{h}\n"), format!("{h}  {FILE}\r\n"), format!("{h} *{FILE}")] {
            assert_eq!(sidecar_hash(ok.as_bytes()).as_deref(), Ok(h.as_str()), "{ok:?}");
        }
        for bad in [format!("{h}  other.json"), format!("{h}\n{h}"), "zz".repeat(32), format!("{h}  {FILE}\n\n"), String::new(), "é".repeat(40)] {
            assert!(sidecar_hash(bad.as_bytes()).is_err(), "{bad:?}");
        }
    }

    /// Deterministic bytes standing for a downloaded ZIP in parts.
    fn parts_of(data: &[u8], cuts: &[usize]) -> Engine {
        let mut e = engine("v2.5.0");
        e.zip_sha256 = hex::encode(Sha256::digest(data));
        e.zip_size = data.len() as u64;
        let mut start = 0;
        e.parts = cuts
            .iter()
            .copied()
            .chain(std::iter::once(data.len()))
            .enumerate()
            .map(|(i, end)| {
                let p = Part { name: format!("{}.{:03}", e.zip_name, i + 1), size: (end - start) as u64, sha256: hex::encode(Sha256::digest(&data[start..end])) };
                start = end;
                p
            })
            .collect();
        e
    }

    fn run(e: &Engine, received: &[&[u8]]) -> Result<(), String> {
        let mut v = PartVerifier::new(e);
        for part in received {
            for chunk in part.chunks(7) {
                v.feed(chunk)?;
            }
            v.end_part()?;
        }
        v.finish()
    }

    #[test]
    fn parts_are_checked_one_by_one_and_as_a_whole() {
        let data: Vec<u8> = (0..300u32).map(|i| (i * 31 % 251) as u8).collect();
        let e = parts_of(&data, &[100, 220]);
        assert!(run(&e, &[&data[..100], &data[100..220], &data[220..]]).is_ok());
        // A truncated last part.
        assert!(run(&e, &[&data[..100], &data[100..220], &data[220..290]]).unwrap_err().starts_with("Incomplete"));
        // A part that is too long.
        assert!(run(&e, &[&data[..101]]).unwrap_err().starts_with("Oversized"));
        // A flipped byte in the middle part: that part's SHA-256 fails even though the size is right.
        let mut bad = data.clone();
        bad[150] ^= 1;
        assert!(run(&e, &[&bad[..100], &bad[100..220], &bad[220..]]).unwrap_err().contains("SHA-256 mismatch in"));
        // Whole parts missing.
        assert_eq!(run(&e, &[&data[..100]]).unwrap_err(), "missing parts");
        // More parts than listed.
        let mut v = PartVerifier::new(&e);
        for part in [&data[..100], &data[100..220], &data[220..]] {
            v.feed(part).unwrap();
            v.end_part().unwrap();
        }
        assert!(v.feed(b"x").is_err());
        // Right parts, wrong whole: the ZIP hash the catalog states is not the parts' (a catalog
        // that mixes parts of two builds).
        let mut mixed = e.clone();
        mixed.zip_sha256 = hex_of(3);
        assert!(run(&mixed, &[&data[..100], &data[100..220], &data[220..]]).unwrap_err().contains("SHA-256 mismatch"));
    }

    #[test]
    fn an_update_is_offered_only_for_a_newer_version_of_a_channel_the_player_follows() {
        let all = [engine("v2.5.0"), engine("v2.5.0-rc1"), engine("v2.5.0-test1"), engine("v2.4.0")];
        let inst = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // A stable player is offered the stable release, never a test or a candidate.
        let u = update_for(&all, &inst(&["v2.4.0"]), "v2.4.0", "1.8.0", "es").unwrap();
        assert_eq!((u.tag.as_str(), u.channel, u.from.as_str(), u.notes.as_str()), ("v2.5.0", "stable", "v2.4.0", "notas"));
        assert_eq!(update_for(&all, &inst(&["v2.4.0"]), "v2.4.0", "1.8.0", "en").unwrap().notes, "notes");
        let no_stable = [engine("v2.5.0-rc1"), engine("v2.5.0-test1"), engine("v2.4.0")];
        assert!(update_for(&no_stable, &inst(&["v2.4.0"]), "v2.4.0", "1.8.0", "es").is_none());
        // A test player follows everything newer; a candidate player candidates and stable.
        assert_eq!(update_for(&no_stable, &inst(&["v2.4.0-test4"]), "v2.4.0-test4", "1.8.0", "es").unwrap().tag, "v2.5.0-rc1");
        assert_eq!(update_for(&[engine("v2.5.0-test1")], &inst(&["v2.4.0"]), "v2.4.0", "1.8.0", "es"), None);
        assert_eq!(update_for(&[engine("v2.5.0-test1")], &inst(&["v2.4.0-test4"]), "v2.4.0-test4", "1.8.0", "es").unwrap().tag, "v2.5.0-test1");
        assert_eq!(update_for(&no_stable, &inst(&["v2.5.0-test1"]), "v2.5.0-test1", "1.8.0", "es").unwrap().tag, "v2.5.0-rc1");
        // Nothing when up to date, when the newer one is installed already, or nothing is installed.
        assert!(update_for(&all, &inst(&["v2.5.0"]), "v2.5.0", "1.8.0", "es").is_none());
        assert!(update_for(&all, &inst(&["v2.4.0", "v2.5.0"]), "v2.4.0", "1.8.0", "es").is_none());
        assert!(update_for(&all, &[], "", "1.8.0", "es").is_none());
        assert!(update_for(&all, &inst(&["v2.3.0"]), "v2.4.0", "1.8.0", "es").is_none(), "the played version is not installed");
    }

    #[test]
    fn an_update_that_needs_a_newer_launcher_says_so() {
        let mut new = engine("v2.5.0");
        new.min_launcher = "1.9.0".into();
        new.reprepare = true;
        let inst = vec!["v2.4.0".to_string()];
        let u = update_for(&[new.clone()], &inst, "v2.4.0", "1.8.0", "es").unwrap();
        assert!(u.launcher_too_old && u.reprepare);
        assert!(!update_for(&[new.clone()], &inst, "v2.4.0", "1.9.0", "es").unwrap().launcher_too_old);
        assert!(!new.launcher_ok("1.8.9") && new.launcher_ok("1.10.0") && new.launcher_ok("2.0.0"));
        assert!(!new.launcher_ok("garbage"));
        assert!(engine("v2.5.0").launcher_ok("0.0.1"));
    }

    impl GhRelease {
        fn clone_for_test(&self) -> GhRelease {
            GhRelease {
                tag_name: self.tag_name.clone(),
                name: None,
                prerelease: self.prerelease,
                draft: self.draft,
                published_at: None,
                body: None,
                html_url: String::new(),
                assets: self
                    .assets
                    .iter()
                    .map(|a| GhAsset { name: a.name.clone(), size: a.size, digest: a.digest.clone(), browser_download_url: a.browser_download_url.clone() })
                    .collect(),
            }
        }
    }

    /// With `VICTORY_TEST_CATALOG` naming a catalog.json written by GEN_CATALOG.ps1: the launcher reads it.
    #[test]
    fn a_catalog_written_by_the_script_is_read() {
        let Some(path) = std::env::var_os("VICTORY_TEST_CATALOG") else { return };
        let bytes = std::fs::read(path).unwrap();
        let c = Catalog::parse(&bytes).unwrap();
        assert!(c.engines.iter().any(|e| e.tag == "v2.4.0" && !e.runtime_files.is_empty()));
    }
}
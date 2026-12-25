use anyhow::{anyhow, bail, Context, Result};
use sha1::{Digest, Sha1};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

// ---------------------------------------------------------------------------
// Pure-Rust Bencode encoder & decoder for inspecting and creating .torrent files
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub enum BValue {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<BValue>),
    Dict(BTreeMap<Vec<u8>, BValue>),
}

impl BValue {
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self {
            BValue::Int(n) => {
                out.push(b'i');
                out.extend_from_slice(n.to_string().as_bytes());
                out.push(b'e');
            }
            BValue::Bytes(b) => {
                out.extend_from_slice(b.len().to_string().as_bytes());
                out.push(b':');
                out.extend_from_slice(b);
            }
            BValue::List(items) => {
                out.push(b'l');
                for item in items {
                    item.encode(out);
                }
                out.push(b'e');
            }
            BValue::Dict(map) => {
                out.push(b'd');
                for (k, v) in map {
                    out.extend_from_slice(k.len().to_string().as_bytes());
                    out.push(b':');
                    out.extend_from_slice(k);
                    v.encode(out);
                }
                out.push(b'e');
            }
        }
    }

    pub fn as_dict(&self) -> Option<&BTreeMap<Vec<u8>, BValue>> {
        if let BValue::Dict(d) = self {
            Some(d)
        } else {
            None
        }
    }

    pub fn as_list(&self) -> Option<&[BValue]> {
        if let BValue::List(l) = self {
            Some(l)
        } else {
            None
        }
    }

    pub fn as_str(&self) -> Option<String> {
        if let BValue::Bytes(b) = self {
            Some(String::from_utf8_lossy(b).to_string())
        } else {
            None
        }
    }

    pub fn as_int(&self) -> Option<i64> {
        if let BValue::Int(n) = self {
            Some(*n)
        } else {
            None
        }
    }

    pub fn dict_get(&self, key: &str) -> Option<&BValue> {
        self.as_dict()?.get(key.as_bytes())
    }
}

const MAX_BENCODE_DEPTH: usize = 64;

struct BDecoder<'a> {
    data: &'a [u8],
    pos: usize,
    depth: usize,
    info_slice: Option<(usize, usize)>,
}

impl<'a> BDecoder<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            depth: 0,
            info_slice: None,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn decode(&mut self, track_info: bool) -> Result<BValue> {
        let ch = self.peek().ok_or_else(|| anyhow!("Unexpected EOF in bencode"))?;
        match ch {
            b'i' => {
                self.pos += 1;
                let end = self.data[self.pos..]
                    .iter()
                    .position(|&b| b == b'e')
                    .ok_or_else(|| anyhow!("Unterminated integer"))?
                    + self.pos;
                let s = std::str::from_utf8(&self.data[self.pos..end])?;
                let val: i64 = s.parse()?;
                self.pos = end + 1;
                Ok(BValue::Int(val))
            }
            b'l' => {
                if self.depth >= MAX_BENCODE_DEPTH {
                    bail!("Bencode nesting depth limit exceeded");
                }
                self.depth += 1;
                self.pos += 1;
                let mut list = Vec::new();
                while self.peek() != Some(b'e') {
                    list.push(self.decode(false)?);
                }
                self.pos += 1;
                self.depth -= 1;
                Ok(BValue::List(list))
            }
            b'd' => {
                if self.depth >= MAX_BENCODE_DEPTH {
                    bail!("Bencode nesting depth limit exceeded");
                }
                self.depth += 1;
                self.pos += 1;
                let mut dict = BTreeMap::new();
                while self.peek() != Some(b'e') {
                    let key_val = self.decode_bytes()?;
                    let is_info = track_info && key_val == b"info";
                    let start = self.pos;
                    let val = self.decode(false)?;
                    let end = self.pos;
                    if is_info {
                        self.info_slice = Some((start, end));
                    }
                    dict.insert(key_val, val);
                }
                self.pos += 1;
                self.depth -= 1;
                Ok(BValue::Dict(dict))
            }
            b'0'..=b'9' => Ok(BValue::Bytes(self.decode_bytes()?)),
            other => bail!("Invalid bencode token: {}", other as char),
        }
    }

    fn decode_bytes(&mut self) -> Result<Vec<u8>> {
        let colon = self.data[self.pos..]
            .iter()
            .position(|&b| b == b':')
            .ok_or_else(|| anyhow!("Expected ':' in bencode string"))?
            + self.pos;
        let len_str = std::str::from_utf8(&self.data[self.pos..colon])?;
        let len: usize = len_str.parse()?;
        let start = colon + 1;
        let end = start
            .checked_add(len)
            .ok_or_else(|| anyhow!("Bencode byte string length overflow"))?;
        if end > self.data.len() {
            bail!("Bencode byte string out of bounds");
        }
        self.pos = end;
        Ok(self.data[start..end].to_vec())
    }
}

// ---------------------------------------------------------------------------
// Parsed metadata preview for Add Torrent dialog
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize)]
pub struct ParsedTorrentFile {
    pub index: usize,
    pub path: String,
    pub size: u64,
    pub byte_offset: u64,
    pub selected: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ParsedTorrentMeta {
    pub name: String,
    pub info_hash: String,
    pub total_size: u64,
    pub padded_total_size: u64,
    pub piece_length: u64,
    pub comment: String,
    pub created_by: String,
    pub private: bool,
    pub is_multi_file: bool,
    pub trackers: Vec<String>,
    pub files: Vec<ParsedTorrentFile>,
}

pub fn parse_torrent_bytes(bytes: &[u8]) -> Result<ParsedTorrentMeta> {
    let mut dec = BDecoder::new(bytes);
    let root = dec.decode(true)?;
    if root.as_dict().is_none() {
        bail!("Invalid .torrent root (expected dictionary)");
    }

    let info_hash = if let Some((s, e)) = dec.info_slice {
        let mut hasher = Sha1::new();
        hasher.update(&bytes[s..e]);
        hex::encode(hasher.finalize())
    } else {
        bail!("Missing 'info' dictionary in .torrent file");
    };

    let info = root
        .dict_get("info")
        .ok_or_else(|| anyhow!("Missing 'info' dict"))?;
    if info.as_dict().is_none() {
        bail!("Invalid 'info' entry in .torrent file (expected dictionary)");
    }

    let name = info
        .dict_get("name.utf-8")
        .or_else(|| info.dict_get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| "Unnamed torrent".to_string());

    let piece_length = info
        .dict_get("piece length")
        .and_then(|v| v.as_int())
        .filter(|&n| n > 0)
        .ok_or_else(|| anyhow!("Invalid or missing 'piece length' in .torrent file"))?
        as u64;

    match info.dict_get("pieces") {
        Some(BValue::Bytes(p)) if !p.is_empty() && p.len() % 20 == 0 => {}
        _ => bail!("Invalid or missing 'pieces' in .torrent file"),
    }

    let comment = root
        .dict_get("comment")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let created_by = root
        .dict_get("created by")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let private = info
        .dict_get("private")
        .and_then(|v| v.as_int())
        == Some(1);

    let mut trackers = Vec::new();
    if let Some(ann) = root.dict_get("announce").and_then(|v| v.as_str())
        && !ann.is_empty()
    {
        trackers.push(ann);
    }
    if let Some(tiers) = root.dict_get("announce-list").and_then(|v| v.as_list()) {
        for tier in tiers {
            if let Some(urls) = tier.as_list() {
                for u in urls {
                    if let Some(s) = u.as_str()
                        && !s.is_empty()
                        && !trackers.contains(&s)
                    {
                        trackers.push(s);
                    }
                }
            }
        }
    }

    let mut files = Vec::new();
    let mut total_size = 0u64;
    let mut padded_total_size = 0u64;
    let is_multi_file = info.dict_get("files").and_then(|v| v.as_list()).is_some();

    if let Some(file_list) = info.dict_get("files").and_then(|v| v.as_list()) {
        for (idx, item) in file_list.iter().enumerate() {
            let len = item
                .dict_get("length")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                .max(0) as u64;
            let file_offset = padded_total_size;
            padded_total_size = padded_total_size.saturating_add(len);
            // Skip BEP 47 padding files while preserving real file indices & byte offsets
            let is_padding = item
                .dict_get("attr")
                .and_then(|v| v.as_str())
                .is_some_and(|a| a.contains('p'));
            if is_padding {
                continue;
            }
            let path_parts: Vec<String> = item
                .dict_get("path.utf-8")
                .or_else(|| item.dict_get("path"))
                .and_then(|v| v.as_list())
                .map(|l| l.iter().filter_map(|p| p.as_str()).collect())
                .unwrap_or_default();
            let path = if path_parts.is_empty() {
                format!("file_{}", idx)
            } else {
                path_parts.join("/")
            };
            total_size = total_size.saturating_add(len);
            files.push(ParsedTorrentFile {
                index: idx,
                path,
                size: len,
                byte_offset: file_offset,
                selected: true,
            });
        }
    } else {
        let len = info
            .dict_get("length")
            .and_then(|v| v.as_int())
            .unwrap_or(0)
            .max(0) as u64;
        total_size = len;
        padded_total_size = len;
        files.push(ParsedTorrentFile {
            index: 0,
            path: name.clone(),
            size: len,
            byte_offset: 0,
            selected: true,
        });
    }

    Ok(ParsedTorrentMeta {
        name,
        info_hash,
        total_size,
        padded_total_size,
        piece_length,
        comment,
        created_by,
        private,
        is_multi_file,
        trackers,
        files,
    })
}

// ---------------------------------------------------------------------------
// Create .torrent file from a local file or directory
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct CreateTorrentConfig {
    pub source_path: PathBuf,
    pub output_torrent_path: PathBuf,
    pub trackers: Vec<String>,
    pub piece_size: Option<u64>, // None = Auto
    pub comment: String,
    pub private: bool,
}

#[derive(Debug, Clone)]
pub struct CreateTorrentProgress {
    pub hashed_bytes: Arc<AtomicU64>,
    pub total_bytes: Arc<AtomicU64>,
    pub cancelled: Arc<AtomicBool>,
}

impl CreateTorrentProgress {
    pub fn new() -> Self {
        Self {
            hashed_bytes: Arc::new(AtomicU64::new(0)),
            total_bytes: Arc::new(AtomicU64::new(0)),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn fraction(&self) -> f32 {
        let total = self.total_bytes.load(Ordering::Relaxed);
        if total == 0 {
            0.0
        } else {
            (self.hashed_bytes.load(Ordering::Relaxed) as f64 / total as f64).clamp(0.0, 1.0)
                as f32
        }
    }
}

const MAX_DIR_DEPTH: usize = 64;

fn collect_files_recursive(
    base: &Path,
    dir: &Path,
    cancelled: &AtomicBool,
    out: &mut Vec<(Vec<String>, PathBuf, u64)>,
) -> Result<()> {
    collect_files_recursive_inner(base, dir, cancelled, out, 0)
}

fn collect_files_recursive_inner(
    base: &Path,
    dir: &Path,
    cancelled: &AtomicBool,
    out: &mut Vec<(Vec<String>, PathBuf, u64)>,
    depth: usize,
) -> Result<()> {
    if cancelled.load(Ordering::Relaxed) {
        bail!("Cancelled by user");
    }
    if depth > MAX_DIR_DEPTH {
        bail!("Directory nesting depth exceeds limit ({MAX_DIR_DEPTH})");
    }
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        if cancelled.load(Ordering::Relaxed) {
            bail!("Cancelled by user");
        }
        let path = entry.path();
        // Use symlink_metadata so NTFS junctions / cyclic symlinks never cause infinite recursion.
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_files_recursive_inner(base, &path, cancelled, out, depth + 1)?;
        } else if meta.is_file() {
            let rel = path.strip_prefix(base)?;
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect();
            out.push((parts, path, meta.len()));
        }
    }
    Ok(())
}

const MIN_PIECE_SIZE: u64 = 16 * 1024;
const MAX_PIECE_SIZE: u64 = 64 * 1024 * 1024;

pub fn validate_piece_size(piece_size: Option<u64>, total_size: u64) -> Result<u64> {
    match piece_size {
        Some(ps) => {
            if !(MIN_PIECE_SIZE..=MAX_PIECE_SIZE).contains(&ps) || !ps.is_power_of_two() {
                bail!("Размер куска должен быть степенью двойки от 16 КБ до 64 МБ");
            }
            Ok(ps)
        }
        None => Ok(choose_auto_piece_size(total_size)),
    }
}

fn choose_auto_piece_size(total_size: u64) -> u64 {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * KIB;
    if total_size < 16 * MIB {
        64 * KIB
    } else if total_size < 64 * MIB {
        256 * KIB
    } else if total_size < 256 * MIB {
        512 * KIB
    } else if total_size < 1024 * MIB {
        MIB
    } else if total_size < 4 * 1024 * MIB {
        2 * MIB
    } else if total_size < 16 * 1024 * MIB {
        4 * MIB
    } else {
        8 * MIB
    }
}

fn normalize_path_for_compare(p: &Path) -> String {
    let s = p.to_string_lossy();
    let stripped = s.strip_prefix(r"\\?\").unwrap_or(&s);
    stripped
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

pub fn validate_torrent_output_path(source: &Path, output: &Path) -> Result<()> {
    let src_canon = fs::canonicalize(source)
        .with_context(|| format!("Cannot access source path: {}", source.display()))?;
    if output.is_dir() {
        bail!("Путь сохранения указывает на папку, а не на файл");
    }
    let out_resolved = if output.exists() {
        fs::canonicalize(output)?
    } else {
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let parent_canon = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
        match output.file_name() {
            Some(name) => parent_canon.join(name),
            None => bail!("Output .torrent path must include a file name"),
        }
    };

    let src_norm = normalize_path_for_compare(&src_canon);
    let out_norm = normalize_path_for_compare(&out_resolved);

    if out_norm == src_norm {
        bail!("Файл сохранения совпадает с исходным путём");
    }
    if src_canon.is_dir() && out_norm.starts_with(&format!("{src_norm}\\")) {
        bail!("Нельзя сохранять .torrent внутри исходной папки");
    }
    Ok(())
}

pub fn create_torrent_file(
    cfg: &CreateTorrentConfig,
    progress: &CreateTorrentProgress,
) -> Result<String> {
    validate_torrent_output_path(&cfg.source_path, &cfg.output_torrent_path)?;

    let meta = fs::metadata(&cfg.source_path)
        .with_context(|| format!("Cannot access source path: {}", cfg.source_path.display()))?;

    let root_name = cfg
        .source_path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "torrent".to_string());

    let is_dir = meta.is_dir();
    let mut files: Vec<(Vec<String>, PathBuf, u64)> = Vec::new();
    if is_dir {
        collect_files_recursive(
            &cfg.source_path,
            &cfg.source_path,
            &progress.cancelled,
            &mut files,
        )?;
        if files.is_empty() {
            bail!("Selected directory contains no files");
        }
    } else {
        files.push((vec![root_name.clone()], cfg.source_path.clone(), meta.len()));
    }

    let total_size: u64 = files.iter().map(|(_, _, l)| *l).sum();
    if total_size == 0 {
        bail!("Total content size is 0 bytes");
    }
    if total_size > i64::MAX as u64 {
        bail!("Total content size exceeds bencode integer limit");
    }
    progress.total_bytes.store(total_size, Ordering::Relaxed);

    let piece_len = validate_piece_size(cfg.piece_size, total_size)?;

    let mut pieces_concat: Vec<u8> =
        Vec::with_capacity(((total_size / piece_len) as usize + 1) * 20);
    let mut buf = vec![0u8; 256 * 1024];
    let mut hasher = Sha1::new();
    let mut current_piece_filled = 0u64;
    let mut hashed_total = 0u64;

    for (_, path, expected_len) in &files {
        let mut f = File::open(path)?;
        let mut file_read = 0u64;
        loop {
            if progress.cancelled.load(Ordering::Relaxed) {
                bail!("Cancelled by user");
            }
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            file_read = file_read.saturating_add(n as u64);
            if file_read > *expected_len {
                bail!(
                    "Файл изменился (увеличился) во время хэширования: {}",
                    path.display()
                );
            }
            let mut offset = 0usize;
            while offset < n {
                let remaining_in_piece = (piece_len - current_piece_filled) as usize;
                let take = (n - offset).min(remaining_in_piece);
                hasher.update(&buf[offset..offset + take]);
                current_piece_filled += take as u64;
                offset += take;
                hashed_total += take as u64;
                progress.hashed_bytes.store(hashed_total, Ordering::Relaxed);

                if current_piece_filled == piece_len {
                    let digest = hasher.finalize_reset();
                    pieces_concat.extend_from_slice(&digest);
                    current_piece_filled = 0;
                }
            }
        }
        if file_read != *expected_len {
            bail!(
                "Размер файла изменился во время хэширования: {} (ожидалось {} Б, прочитано {} Б)",
                path.display(),
                expected_len,
                file_read
            );
        }
    }
    if hashed_total != total_size {
        bail!(
            "Общий размер файлов изменился во время хэширования (ожидалось {} Б, прочитано {} Б)",
            total_size,
            hashed_total
        );
    }
    if current_piece_filled > 0 {
        let digest = hasher.finalize();
        pieces_concat.extend_from_slice(&digest);
    }

    let mut info = BTreeMap::new();
    info.insert(b"name".to_vec(), BValue::Bytes(root_name.into_bytes()));
    info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
    info.insert(b"pieces".to_vec(), BValue::Bytes(pieces_concat));
    if cfg.private {
        info.insert(b"private".to_vec(), BValue::Int(1));
    }

    if is_dir {
        let mut bfiles = Vec::with_capacity(files.len());
        for (parts, _, len) in &files {
            let mut fdict = BTreeMap::new();
            fdict.insert(b"length".to_vec(), BValue::Int(*len as i64));
            let bpath = parts
                .iter()
                .map(|p| BValue::Bytes(p.as_bytes().to_vec()))
                .collect();
            fdict.insert(b"path".to_vec(), BValue::List(bpath));
            bfiles.push(BValue::Dict(fdict));
        }
        info.insert(b"files".to_vec(), BValue::List(bfiles));
    } else {
        info.insert(b"length".to_vec(), BValue::Int(total_size as i64));
    }

    let info_val = BValue::Dict(info);
    let mut info_encoded = Vec::new();
    info_val.encode(&mut info_encoded);
    let mut ih = Sha1::new();
    ih.update(&info_encoded);
    let info_hash_hex = hex::encode(ih.finalize());

    let mut root = BTreeMap::new();
    let clean_trackers: Vec<String> = cfg
        .trackers
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if let Some(first) = clean_trackers.first() {
        root.insert(
            b"announce".to_vec(),
            BValue::Bytes(first.as_bytes().to_vec()),
        );
    }
    if clean_trackers.len() > 1 {
        let tiers = clean_trackers
            .iter()
            .map(|t| BValue::List(vec![BValue::Bytes(t.as_bytes().to_vec())]))
            .collect();
        root.insert(b"announce-list".to_vec(), BValue::List(tiers));
    }
    if !cfg.comment.trim().is_empty() {
        root.insert(
            b"comment".to_vec(),
            BValue::Bytes(cfg.comment.trim().as_bytes().to_vec()),
        );
    }
    root.insert(
        b"created by".to_vec(),
        BValue::Bytes(concat!("MqTorrent ", env!("CARGO_PKG_VERSION")).as_bytes().to_vec()),
    );
    root.insert(
        b"creation date".to_vec(),
        BValue::Int(chrono::Utc::now().timestamp()),
    );
    root.insert(b"info".to_vec(), info_val);

    let mut out_bytes = Vec::new();
    BValue::Dict(root).encode(&mut out_bytes);

    if let Some(parent) = cfg.output_torrent_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        "{}.{}.tmp",
        cfg.output_torrent_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("out.torrent"),
        std::process::id()
    );
    let tmp_path = cfg.output_torrent_path.with_file_name(tmp_name);
    {
        let mut out_file = File::create(&tmp_path)?;
        out_file.write_all(&out_bytes)?;
        let _ = out_file.sync_all();
    }
    if let Err(e) = fs::rename(&tmp_path, &cfg.output_torrent_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e.into());
    }

    Ok(info_hash_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bencode_roundtrip_and_parse_torrent() {
        let mut info = BTreeMap::new();
        info.insert(b"name".to_vec(), BValue::Bytes(b"sample.bin".to_vec()));
        info.insert(b"length".to_vec(), BValue::Int(4096));
        info.insert(b"piece length".to_vec(), BValue::Int(65536));
        info.insert(b"pieces".to_vec(), BValue::Bytes(vec![0u8; 20]));

        let mut root = BTreeMap::new();
        root.insert(
            b"announce".to_vec(),
            BValue::Bytes(b"udp://tracker.example.org:1337/announce".to_vec()),
        );
        root.insert(b"comment".to_vec(), BValue::Bytes(b"Test comment".to_vec()));
        root.insert(b"info".to_vec(), BValue::Dict(info));

        let mut bytes = Vec::new();
        BValue::Dict(root).encode(&mut bytes);

        let meta = parse_torrent_bytes(&bytes).expect("valid torrent");
        assert_eq!(meta.name, "sample.bin");
        assert_eq!(meta.total_size, 4096);
        assert_eq!(meta.info_hash.len(), 40);
        assert_eq!(meta.files.len(), 1);
        assert_eq!(meta.files[0].path, "sample.bin");
        assert_eq!(meta.trackers, vec!["udp://tracker.example.org:1337/announce"]);
        assert_eq!(meta.comment, "Test comment");
    }

    #[test]
    fn test_bencode_rejects_overflow_deep_nesting_and_bad_info() {
        // Integer overflow in byte string length must fail cleanly instead of panicking
        let huge = format!("{}:abc", usize::MAX);
        assert!(parse_torrent_bytes(huge.as_bytes()).is_err());

        // Deeply nested lists beyond MAX_BENCODE_DEPTH must fail cleanly instead of overflowing stack
        let mut nested = vec![b'l'; MAX_BENCODE_DEPTH + 20];
        nested.extend(vec![b'e'; MAX_BENCODE_DEPTH + 20]);
        assert!(parse_torrent_bytes(&nested).is_err());

        // Non-dict 'info' entry must be rejected
        assert!(parse_torrent_bytes(b"d4:infoi42ee").is_err());

        // Dict 'info' missing 'pieces' / 'piece length' must be rejected
        assert!(parse_torrent_bytes(b"d4:infod4:name4:teste").is_err());
        assert!(parse_torrent_bytes(b"d4:infod4:name4:test6:lengthi10eee").is_err());
    }

    #[test]
    fn test_parse_torrent_skips_bep47_padding_files_and_keeps_indices() {
        let mut f0 = BTreeMap::new();
        f0.insert(b"length".to_vec(), BValue::Int(1000));
        f0.insert(
            b"path".to_vec(),
            BValue::List(vec![BValue::Bytes(b"a.bin".to_vec())]),
        );

        let mut pad = BTreeMap::new();
        pad.insert(b"attr".to_vec(), BValue::Bytes(b"p".to_vec()));
        pad.insert(b"length".to_vec(), BValue::Int(64536));
        pad.insert(
            b"path".to_vec(),
            BValue::List(vec![
                BValue::Bytes(b".pad".to_vec()),
                BValue::Bytes(b"64536".to_vec()),
            ]),
        );

        let mut f2 = BTreeMap::new();
        f2.insert(b"length".to_vec(), BValue::Int(2000));
        f2.insert(
            b"path".to_vec(),
            BValue::List(vec![BValue::Bytes(b"b.bin".to_vec())]),
        );

        let mut info = BTreeMap::new();
        info.insert(b"name".to_vec(), BValue::Bytes(b"hybrid".to_vec()));
        info.insert(b"piece length".to_vec(), BValue::Int(65536));
        info.insert(b"pieces".to_vec(), BValue::Bytes(vec![0u8; 40]));
        info.insert(
            b"files".to_vec(),
            BValue::List(vec![BValue::Dict(f0), BValue::Dict(pad), BValue::Dict(f2)]),
        );

        let mut root = BTreeMap::new();
        root.insert(b"info".to_vec(), BValue::Dict(info));

        let mut bytes = Vec::new();
        BValue::Dict(root).encode(&mut bytes);

        let meta = parse_torrent_bytes(&bytes).expect("valid hybrid torrent");
        assert_eq!(meta.total_size, 3000);
        assert_eq!(meta.padded_total_size, 67536);
        assert_eq!(meta.files.len(), 2);
        assert_eq!(meta.files[0].index, 0);
        assert_eq!(meta.files[0].path, "a.bin");
        assert_eq!(meta.files[0].byte_offset, 0);
        assert_eq!(meta.files[1].index, 2);
        assert_eq!(meta.files[1].path, "b.bin");
        assert_eq!(meta.files[1].byte_offset, 65536);
    }

    #[test]
    fn test_collect_files_recursive_respects_cancellation() {
        let tmp = std::env::temp_dir().join(format!("mqtorrent_cancel_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("f.txt"), b"hello").unwrap();

        let cancelled = AtomicBool::new(true);
        let mut out = Vec::new();
        let res = collect_files_recursive(&tmp, &tmp, &cancelled, &mut out);
        assert!(res.is_err());
        assert!(out.is_empty());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_parse_torrent_private_and_multi_file_single_item() {
        let mut f0 = BTreeMap::new();
        f0.insert(b"length".to_vec(), BValue::Int(512));
        f0.insert(
            b"path".to_vec(),
            BValue::List(vec![BValue::Bytes(b"movie.mkv".to_vec())]),
        );

        let mut info = BTreeMap::new();
        info.insert(b"name".to_vec(), BValue::Bytes(b"Movie.2026.1080p".to_vec()));
        info.insert(b"piece length".to_vec(), BValue::Int(65536));
        info.insert(b"pieces".to_vec(), BValue::Bytes(vec![0u8; 20]));
        info.insert(b"private".to_vec(), BValue::Int(1));
        info.insert(b"files".to_vec(), BValue::List(vec![BValue::Dict(f0)]));

        let mut root = BTreeMap::new();
        root.insert(b"info".to_vec(), BValue::Dict(info));

        let mut bytes = Vec::new();
        BValue::Dict(root).encode(&mut bytes);

        let meta = parse_torrent_bytes(&bytes).expect("valid private multi-file torrent");
        assert!(meta.private);
        assert!(meta.is_multi_file);
        assert_eq!(meta.files.len(), 1);
    }

    #[test]
    fn test_validate_torrent_output_path_prevents_overwrite_and_inside_dir() {
        let tmp = std::env::temp_dir().join(format!("mqtorrent_outchk_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let src_file = tmp.join("movie.mkv");
        std::fs::write(&src_file, b"video").unwrap();

        // Overwriting source file itself must be rejected
        assert!(validate_torrent_output_path(&src_file, &src_file).is_err());
        // Saving to a directory must be rejected
        assert!(validate_torrent_output_path(&src_file, &tmp).is_err());
        // Saving inside a source directory must be rejected
        assert!(validate_torrent_output_path(&tmp, &tmp.join("inside.torrent")).is_err());
        // Saving next to source file with .torrent suffix must succeed
        assert!(validate_torrent_output_path(&src_file, &tmp.join("movie.mkv.torrent")).is_ok());

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_validate_piece_size_enforces_power_of_two_and_bounds() {
        assert!(validate_piece_size(Some(16 * 1024), 1000).is_ok());
        assert!(validate_piece_size(Some(1024 * 1024), 1000).is_ok());
        assert!(validate_piece_size(Some(64 * 1024 * 1024), 1000).is_ok());
        assert!(validate_piece_size(Some(0), 1000).is_err());
        assert!(validate_piece_size(Some(8192), 1000).is_err());
        assert!(validate_piece_size(Some(100_000), 1000).is_err());
        assert!(validate_piece_size(Some(u64::MAX), 1000).is_err());
        assert!(validate_piece_size(Some((i64::MAX as u64) + 1), 1000).is_err());
    }
}

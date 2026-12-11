//! 解析 Electron ASAR 索引，并保留原始内容区来重写指定资源。

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::{File, Metadata};
use std::io::{self, Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
#[cfg(windows)]
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

const PREFIX_SIZE: u64 = 16;
const MAX_HEADER_SIZE: u64 = 32 * 1024 * 1024;
const MAX_ENTRY_SIZE: u64 = 64 * 1024 * 1024;
const MAX_BLOCK_SIZE: usize = 16 * 1024 * 1024;
const MAX_SAFE_OFFSET: u64 = (1 << 53) - 1;

/// 一个资源在 ASAR 内容区内的位置。
#[derive(Clone, Copy)]
struct PackedEntry {
    offset: u64,
    size: u64,
}

/// 文件身份，用于拒绝打开索引后被更改的源归档。
#[derive(PartialEq, Eq)]
struct FileIdentity {
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
    size: u64,
    #[cfg(unix)]
    modified_at: (i64, i64),
    #[cfg(unix)]
    changed_at: (i64, i64),
    #[cfg(windows)]
    created_at: u64,
    #[cfg(windows)]
    modified_at: u64,
}

impl From<Metadata> for FileIdentity {
    fn from(metadata: Metadata) -> Self {
        Self {
            #[cfg(unix)]
            device: metadata.dev(),
            #[cfg(unix)]
            inode: metadata.ino(),
            size: metadata.len(),
            #[cfg(unix)]
            modified_at: (metadata.mtime(), metadata.mtime_nsec()),
            #[cfg(unix)]
            changed_at: (metadata.ctime(), metadata.ctime_nsec()),
            #[cfg(windows)]
            created_at: metadata.creation_time(),
            #[cfg(windows)]
            modified_at: metadata.last_write_time(),
        }
    }
}

fn open_archive_file(path: &Path) -> io::Result<File> {
    #[cfg(windows)]
    {
        // FILE_SHARE_READ allows the running app to read stock files and excludes writers.
        File::options().read(true).share_mode(1).open(path)
    }
    #[cfg(not(windows))]
    File::open(path)
}

/// 一个已校验索引和源文件身份的 ASAR 归档。
pub(crate) struct Archive {
    source_path: PathBuf,
    source_identity: FileIdentity,
    header: Value,
    header_bytes: Vec<u8>,
    header_digest: String,
    payload_offset: u64,
    entries: HashMap<String, PackedEntry>,
}

impl Archive {
    /// 读取并校验 Pickle 文件头、JSON 索引和所有打包资源的偏移。
    pub(crate) fn open(path: &Path) -> Result<Self> {
        let mut source =
            open_archive_file(path).with_context(|| format!("Read {}", path.display()))?;
        let metadata = source.metadata()?;
        ensure!(
            metadata.is_file() && metadata.len() <= MAX_SAFE_OFFSET,
            "Invalid ASAR file size or type."
        );
        let source_identity = FileIdentity::from(metadata);
        let mut prefix = [0; PREFIX_SIZE as usize];
        source
            .read_exact(&mut prefix)
            .context("Read ASAR Pickle prefix")?;
        let [outer, header_size, inner, json_size] = [0, 4, 8, 12].map(|offset| {
            u64::from(u32::from_le_bytes(
                prefix[offset..offset + 4].try_into().unwrap(),
            ))
        });
        let padding = json_size.next_multiple_of(4) - json_size;
        let payload_offset = 8 + header_size;
        ensure!(
            outer == 4
                && header_size == 8 + json_size + padding
                && inner + 4 == header_size
                && header_size <= MAX_HEADER_SIZE
                && payload_offset <= source_identity.size,
            "Invalid ASAR Pickle header."
        );
        let mut header_bytes = vec![0; json_size as usize];
        source
            .read_exact(&mut header_bytes)
            .context("Read ASAR JSON index")?;
        let mut padding_bytes = [0; 3];
        source.read_exact(&mut padding_bytes[..padding as usize])?;
        ensure!(padding_bytes == [0; 3], "Invalid ASAR index padding.");
        let UniqueJson(header) =
            serde_json::from_slice(&header_bytes).context("Invalid ASAR JSON header")?;
        let files = header
            .get("files")
            .and_then(Value::as_object)
            .context("ASAR header has no file index")?;
        let mut entries = HashMap::new();
        index_entries(
            files,
            "",
            source_identity.size - payload_offset,
            &mut entries,
        )?;
        ensure!(
            FileIdentity::from(source.metadata()?) == source_identity,
            "ASAR changed during inspection."
        );
        let header_digest = sha256(&header_bytes);
        Ok(Self {
            source_path: path.to_path_buf(),
            source_identity,
            header,
            header_bytes,
            header_digest,
            payload_offset,
            entries,
        })
    }

    /// 返回 Electron 使用的 JSON 索引摘要。
    pub(crate) fn header_digest(&self) -> &str {
        &self.header_digest
    }

    /// 枚举打包资源的路径，解包资源与符号链接仍交由 Electron 解析。
    pub(crate) fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    /// 读取一个打包资源，校验源归档未在读取期间发生变化。
    pub(crate) fn read(&self, path: &str) -> Result<Vec<u8>> {
        let entry = self.entry(path)?;
        let mut source = self.open_source()?;
        source.seek(SeekFrom::Start(self.payload_offset + entry.offset))?;
        let mut bytes = vec![0; entry.size as usize];
        source
            .read_exact(&mut bytes)
            .with_context(|| format!("Read ASAR resource {path}"))?;
        self.verify_source(&source)?;
        Ok(bytes)
    }

    /// 按顺序叠加只允许唯一匹配的 JavaScript 修改。
    #[cfg(unix)]
    pub(crate) fn add_javascript_edits(
        &self,
        path: &str,
        edits: &[(&str, &str)],
        replacements: &mut Vec<(String, Vec<u8>)>,
    ) -> Result<()> {
        let pending = replacements.iter_mut().find(|(name, _)| name == path);
        let bytes = match &pending {
            Some((_, bytes)) => bytes.clone(),
            None => self.read(path)?,
        };
        let mut script = String::from_utf8(bytes).with_context(|| format!("Read {path}"))?;
        for (index, (before, after)) in edits.iter().enumerate() {
            let mut matches = script.match_indices(before);
            let (start, _) = matches
                .next()
                .with_context(|| format!("Missing JavaScript edit {} in {path}", index + 1))?;
            ensure!(
                matches.next().is_none(),
                "Ambiguous JavaScript edit {} in {path}",
                index + 1
            );
            script.replace_range(start..start + before.len(), after);
        }
        match pending {
            Some((_, bytes)) => *bytes = script.into_bytes(),
            None => replacements.push((path.to_owned(), script.into_bytes())),
        }
        Ok(())
    }

    /// 校验待修改资源的原始摘要，将补丁追加到新归档并返回新索引摘要。
    pub(crate) fn rewrite(
        &self,
        destination: &Path,
        replacements: &[(String, Vec<u8>)],
    ) -> Result<String> {
        let mut source = self.open_source()?;
        let mut header = self.header.clone();
        let mut next_offset = self.source_identity.size - self.payload_offset;
        let mut changed_paths = HashSet::new();
        for (path, bytes) in replacements {
            ensure!(
                changed_paths.insert(path),
                "Repeated ASAR replacement: {path}"
            );
            ensure!(
                bytes.len() as u64 <= MAX_ENTRY_SIZE,
                "ASAR replacement is too large: {path}"
            );
            let entry = self.entry(path)?;
            let node = resource_node(&mut header, path)?;
            let integrity = node
                .get_mut("integrity")
                .and_then(Value::as_object_mut)
                .with_context(|| format!("Missing ASAR integrity metadata: {path}"))?;
            source.seek(SeekFrom::Start(self.payload_offset + entry.offset))?;
            validate_and_update_integrity(&mut source, entry.size, integrity, path, bytes)?;
            node.insert("offset".to_owned(), Value::String(next_offset.to_string()));
            node.insert("size".to_owned(), Value::from(bytes.len() as u64));
            next_offset = next_offset
                .checked_add(bytes.len() as u64)
                .context("ASAR output is too large")?;
        }
        let header_bytes = if replacements.is_empty() {
            self.header_bytes.clone()
        } else {
            serde_json::to_vec(&header)?
        };
        self.write_archive(
            &mut source,
            destination,
            &header_bytes,
            next_offset,
            replacements,
        )?;
        Ok(sha256(&header_bytes))
    }

    fn write_archive(
        &self,
        source: &mut File,
        destination: &Path,
        header_bytes: &[u8],
        payload_size: u64,
        replacements: &[(String, Vec<u8>)],
    ) -> Result<()> {
        let json_size = header_bytes.len() as u64;
        let padding = json_size.next_multiple_of(4) - json_size;
        let header_size = 8 + json_size + padding;
        ensure!(
            header_size <= MAX_HEADER_SIZE && payload_size <= MAX_SAFE_OFFSET - 8 - header_size,
            "ASAR output is too large."
        );
        let directory = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut output = NamedTempFile::new_in(directory).context("Create staged ASAR")?;
        for value in [4, header_size, header_size - 4, json_size] {
            output.write_all(&(value as u32).to_le_bytes())?;
        }
        output.write_all(header_bytes)?;
        output.write_all(&[0; 3][..padding as usize])?;

        let original_payload_size = self.source_identity.size - self.payload_offset;
        source.seek(SeekFrom::Start(self.payload_offset))?;
        let copied = io::copy(&mut source.take(original_payload_size), &mut output)?;
        ensure!(
            copied == original_payload_size,
            "Truncated ASAR source payload."
        );
        for (_, bytes) in replacements {
            output.write_all(bytes)?;
        }
        output.as_file().sync_all()?;
        self.verify_source(source)?;
        output
            .persist_noclobber(destination)
            .with_context(|| format!("Publish ASAR to {}", destination.display()))?;
        Ok(())
    }

    fn open_source(&self) -> Result<File> {
        let source = open_archive_file(&self.source_path)
            .with_context(|| format!("Read {}", self.source_path.display()))?;
        self.verify_source(&source)?;
        Ok(source)
    }

    fn verify_source(&self, source: &File) -> Result<()> {
        ensure!(
            FileIdentity::from(source.metadata()?) == self.source_identity,
            "ASAR changed during inspection."
        );
        Ok(())
    }

    fn entry(&self, path: &str) -> Result<PackedEntry> {
        let entry = self
            .entries
            .get(path)
            .with_context(|| format!("Not a packed ASAR resource: {path}"))?;
        ensure!(
            entry.size <= MAX_ENTRY_SIZE,
            "ASAR resource exceeds the read limit: {path}"
        );
        Ok(*entry)
    }
}

fn index_entries(
    files: &Map<String, Value>,
    prefix: &str,
    payload_size: u64,
    entries: &mut HashMap<String, PackedEntry>,
) -> Result<()> {
    for (name, value) in files {
        ensure!(
            !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\0']),
            "Invalid ASAR entry name: {name:?}"
        );
        let path = format!("{prefix}{name}");
        let node = value
            .as_object()
            .with_context(|| format!("Invalid ASAR entry: {path}"))?;
        if let Some(children) = node.get("files") {
            ensure!(
                !node.contains_key("offset") && !node.contains_key("link"),
                "Invalid ASAR directory: {path}"
            );
            let children = children
                .as_object()
                .with_context(|| format!("Invalid ASAR directory: {path}"))?;
            index_entries(children, &format!("{path}/"), payload_size, entries)?;
            continue;
        }
        let unpacked = match node.get("unpacked") {
            None => false,
            Some(value) => value
                .as_bool()
                .with_context(|| format!("Invalid unpacked flag: {path}"))?,
        };
        if let Some(link) = node.get("link") {
            ensure!(
                link.as_str().is_some_and(|target| !target.is_empty()),
                "Invalid ASAR link: {path}"
            );
            continue;
        }
        if unpacked {
            continue;
        }
        let offset = node
            .get("offset")
            .and_then(Value::as_str)
            .filter(|value| {
                !value.is_empty()
                    && value.len() <= 16
                    && value.bytes().all(|byte| byte.is_ascii_digit())
            })
            .with_context(|| format!("Invalid ASAR offset: {path}"))?
            .parse::<u64>()?;
        let size = node
            .get("size")
            .and_then(Value::as_u64)
            .with_context(|| format!("Invalid ASAR size: {path}"))?;
        ensure!(
            offset <= payload_size && size <= payload_size - offset,
            "ASAR range is outside the payload: {path}"
        );
        entries.insert(path, PackedEntry { offset, size });
    }
    Ok(())
}

fn resource_node<'a>(header: &'a mut Value, path: &str) -> Result<&'a mut Map<String, Value>> {
    let mut node = header;
    for name in path.split('/') {
        node = node
            .get_mut("files")
            .and_then(|files| files.get_mut(name))
            .with_context(|| format!("Missing ASAR resource node: {path}"))?;
    }
    node.as_object_mut()
        .with_context(|| format!("Invalid ASAR resource node: {path}"))
}

fn validate_and_update_integrity(
    source: &mut File,
    size: u64,
    integrity: &mut Map<String, Value>,
    path: &str,
    replacement: &[u8],
) -> Result<()> {
    ensure!(
        integrity.get("algorithm").and_then(Value::as_str) == Some("SHA256"),
        "Unsupported ASAR integrity algorithm: {path}"
    );
    let block_size = integrity
        .get("blockSize")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .filter(|value| (1..=MAX_BLOCK_SIZE).contains(value))
        .with_context(|| format!("Invalid ASAR block size: {path}"))?;
    let blocks = integrity
        .get("blocks")
        .and_then(Value::as_array)
        .with_context(|| format!("Missing ASAR blocks: {path}"))?;
    ensure!(
        blocks.len() == (size as usize).div_ceil(block_size).max(1),
        "Invalid ASAR block count: {path}"
    );

    let mut remaining = size as usize;
    let mut buffer = vec![0; block_size.min(remaining)];
    let mut digest = Sha256::new();
    for block in blocks {
        let count = remaining.min(block_size);
        let data = &mut buffer[..count];
        source.read_exact(data)?;
        let actual = sha256(data);
        ensure!(
            block.as_str() == Some(actual.as_str()),
            "ASAR block hash mismatch: {path}"
        );
        digest.update(data);
        remaining -= count;
    }
    let actual = format!("{:x}", digest.finalize());
    ensure!(
        integrity.get("hash").and_then(Value::as_str) == Some(actual.as_str()),
        "ASAR file hash mismatch: {path}"
    );

    let digest = sha256(replacement);
    let mut blocks: Vec<Value> = replacement
        .chunks(block_size)
        .map(|block| Value::String(sha256(block)))
        .collect();
    if blocks.is_empty() {
        blocks.push(Value::String(digest.clone()));
    }
    integrity.insert("hash".to_owned(), Value::String(digest));
    integrity.insert("blocks".to_owned(), Value::Array(blocks));
    Ok(())
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// 保留 JSON 键顺序作为 Electron 的索引签名输入，同时拒绝含重复键的索引。
struct UniqueJson(Value);

impl<'de> Deserialize<'de> for UniqueJson {
    fn deserialize<D: de::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        struct UniqueJsonVisitor;
        impl<'de> Visitor<'de> for UniqueJsonVisitor {
            type Value = UniqueJson;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON value without duplicate object keys")
            }

            fn visit_unit<E: de::Error>(self) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::Null))
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::Bool(value)))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::from(value)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::from(value)))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> std::result::Result<Self::Value, E> {
                let number =
                    Number::from_f64(value).ok_or_else(|| E::custom("invalid JSON number"))?;
                Ok(UniqueJson(Value::Number(number)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::String(value.to_owned())))
            }

            fn visit_string<E: de::Error>(
                self,
                value: String,
            ) -> std::result::Result<Self::Value, E> {
                Ok(UniqueJson(Value::String(value)))
            }

            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut sequence: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut items = Vec::new();
                while let Some(UniqueJson(value)) = sequence.next_element()? {
                    items.push(value);
                }
                Ok(UniqueJson(Value::Array(items)))
            }

            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut values = Map::new();
                while let Some((key, UniqueJson(value))) = map.next_entry::<String, UniqueJson>()? {
                    if values.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate ASAR JSON key"));
                    }
                }
                Ok(UniqueJson(Value::Object(values)))
            }
        }

        deserializer.deserialize_any(UniqueJsonVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_fixture(path: &Path, header: &[u8], payload: &[u8]) -> Result<()> {
        let mut file = File::create(path)?;
        let padded_size = header.len().next_multiple_of(4);
        for value in [4, padded_size + 8, padded_size + 4, header.len()] {
            file.write_all(&(value as u32).to_le_bytes())?;
        }
        file.write_all(header)?;
        file.write_all(&[0; 3][..padded_size - header.len()])?;
        file.write_all(payload)?;
        Ok(())
    }

    fn fixture_header(hash: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "files": {
                "x": { "files": {
                    "a.js": {"size": 2, "offset": "0", "integrity": {
                        "algorithm": "SHA256", "blockSize": 2, "hash": hash, "blocks": [hash]
                    }},
                    "b.js": {"size": 3, "offset": "2"}
                }},
                "native": {"size": 0, "unpacked": true},
                "link": {"link": "x/a.js"}
            }
        }))
        .unwrap()
    }

    #[test]
    fn rewrite_keeps_original_payload_and_appends_replacement() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let source = directory.path().join("input.asar");
        let output = directory.path().join("output.asar");
        write_fixture(&source, &fixture_header(&sha256(b"ab")), b"abcde")?;
        let archive = Archive::open(&source)?;
        let digest = archive.rewrite(&output, &[("x/a.js".to_owned(), b"replacement".to_vec())])?;
        let patched = Archive::open(&output)?;
        assert_eq!(patched.header_digest(), digest);
        assert_eq!(patched.read("x/a.js")?, b"replacement");
        assert_eq!(patched.read("x/b.js")?, b"cde");
        let raw = std::fs::read(output)?;
        assert_eq!(&raw[patched.payload_offset as usize..], b"abcdereplacement");
        assert_eq!(
            patched.header["files"]["native"],
            archive.header["files"]["native"]
        );
        assert_eq!(
            patched.header["files"]["link"],
            archive.header["files"]["link"]
        );
        Ok(())
    }

    #[test]
    fn empty_rewrite_is_byte_identical_and_refuses_existing_output() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let source = directory.path().join("input.asar");
        let output = directory.path().join("output.asar");
        write_fixture(&source, &fixture_header(&sha256(b"ab")), b"abcde")?;
        let archive = Archive::open(&source)?;
        assert_eq!(archive.rewrite(&output, &[])?, archive.header_digest());
        assert_eq!(std::fs::read(&source)?, std::fs::read(&output)?);
        assert!(archive.rewrite(&output, &[]).is_err());
        Ok(())
    }

    #[test]
    fn rejects_duplicate_and_out_of_bounds_index() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let source = directory.path().join("input.asar");
        write_fixture(&source, br#"{"files":{},"files":{}}"#, b"")?;
        assert!(Archive::open(&source).is_err());
        write_fixture(&source, &fixture_header(&sha256(b"ab")), b"ab")?;
        assert!(Archive::open(&source).is_err());
        Ok(())
    }

    #[test]
    fn invalid_integrity_creates_no_output() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let source = directory.path().join("input.asar");
        let output = directory.path().join("output.asar");
        write_fixture(&source, &fixture_header(&sha256(b"xx")), b"abcde")?;
        let archive = Archive::open(&source)?;
        assert!(
            archive
                .rewrite(&output, &[("x/a.js".to_owned(), b"change".to_vec())])
                .is_err()
        );
        assert!(!output.exists());
        Ok(())
    }

    #[test]
    fn rejects_existing_output_and_changed_source() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let source = directory.path().join("input.asar");
        let output = directory.path().join("output.asar");
        #[cfg(unix)]
        {
            let missing = directory.path().join("not-created");
            std::os::unix::fs::symlink(missing, &output)?;
        }
        #[cfg(windows)]
        std::fs::write(&output, b"existing output")?;
        write_fixture(&source, &fixture_header(&sha256(b"ab")), b"abcde")?;
        let archive = Archive::open(&source)?;
        assert!(archive.rewrite(&output, &[]).is_err());
        #[cfg(unix)]
        assert!(!directory.path().join("not-created").exists());
        #[cfg(windows)]
        assert_eq!(std::fs::read(&output)?, b"existing output");
        File::options().append(true).open(source)?.write_all(b"x")?;
        assert!(archive.read("x/a.js").is_err());
        Ok(())
    }
}

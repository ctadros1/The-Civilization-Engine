use std::collections::HashSet;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use tempfile::NamedTempFile;
use xxhash_rust::xxh3::{Xxh3, xxh3_64};

use crate::error::PersistError;
use crate::format::{
    ChunkInfo, Codec, FOOTER_LEN, Footer, HEADER_LEN, Limits, SectionTag, SnapshotInfo,
    encode_footer, encode_header, encode_manifest,
};
use crate::reader::SnapshotReader;

/// zstd level used unless the caller chooses another. Level 1 favours speed (ADR-0002).
pub const DEFAULT_ZSTD_LEVEL: i32 = 1;

/// How the writer should try to store a chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Compression {
    /// Store the bytes as-is.
    Raw,
    /// Compress with zstd; falls back to raw when compression does not shrink the chunk. The
    /// codec actually used is recorded per chunk.
    Zstd,
}

/// One chunk's worth of a section, ready to be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionData {
    /// Section the chunk belongs to.
    pub tag: SectionTag,
    /// Position within the section, contiguous from zero.
    pub index: u32,
    /// Engine-defined version of the section's encoding.
    pub version: u32,
    /// The decoded bytes.
    pub bytes: Vec<u8>,
    /// How to store them.
    pub compression: Compression,
}

impl SectionData {
    /// Bundles one chunk.
    pub fn new(
        tag: SectionTag,
        index: u32,
        version: u32,
        bytes: Vec<u8>,
        compression: Compression,
    ) -> Self {
        SectionData {
            tag,
            index,
            version,
            bytes,
            compression,
        }
    }
}

/// Streams a snapshot into any writer: header first, chunks as they are added, then manifest and
/// footer on [`SnapshotWriter::finish`].
pub struct SnapshotWriter<W: Write> {
    out: W,
    hasher: Xxh3,
    pos: u64,
    chunks: Vec<ChunkInfo>,
    seen: HashSet<(SectionTag, u32)>,
    zstd_level: i32,
    limits: Limits,
}

impl<W: Write> std::fmt::Debug for SnapshotWriter<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SnapshotWriter")
            .field("pos", &self.pos)
            .field("chunks", &self.chunks.len())
            .field("zstd_level", &self.zstd_level)
            .finish_non_exhaustive()
    }
}

/// The result of finishing a snapshot.
#[derive(Debug)]
pub struct Finished<W> {
    /// The underlying writer, flushed.
    pub out: W,
    /// Total bytes written.
    pub file_len: u64,
    /// Digest of everything before the footer.
    pub body_digest: u64,
    /// The manifest as written.
    pub chunks: Vec<ChunkInfo>,
}

impl<W: Write> SnapshotWriter<W> {
    /// Writes the header and returns a writer ready for chunks.
    pub fn new(mut out: W, info: &SnapshotInfo) -> Result<Self, PersistError> {
        let header = encode_header(info)?;
        out.write_all(&header)?;
        let mut hasher = Xxh3::new();
        hasher.update(&header);
        Ok(SnapshotWriter {
            out,
            hasher,
            pos: HEADER_LEN as u64,
            chunks: Vec::new(),
            seen: HashSet::new(),
            zstd_level: DEFAULT_ZSTD_LEVEL,
            limits: Limits::default(),
        })
    }

    /// Changes the zstd level for subsequent chunks.
    pub fn set_zstd_level(&mut self, level: i32) {
        self.zstd_level = level;
    }

    /// Changes the limits for subsequent chunks; [`Limits::default`] until then.
    pub fn set_limits(&mut self, limits: Limits) {
        self.limits = limits;
    }

    /// Appends one chunk. One the limits do not allow is refused with nothing written.
    pub fn add_chunk(
        &mut self,
        tag: SectionTag,
        index: u32,
        version: u32,
        raw: &[u8],
        compression: Compression,
    ) -> Result<&ChunkInfo, PersistError> {
        check_count(self.chunks.len() as u64 + 1, &self.limits)?;
        check_len(tag, index, raw.len(), self.limits.max_chunk_raw_len)?;
        if !self.seen.insert((tag, index)) {
            return Err(PersistError::DuplicateChunk { tag, index });
        }
        let raw_digest = xxh3_64(raw);
        let compressed = match compression {
            Compression::Raw => None,
            Compression::Zstd => {
                let packed = zstd::bulk::compress(raw, self.zstd_level)?;
                (packed.len() < raw.len()).then_some(packed)
            }
        };
        let (codec, stored): (Codec, &[u8]) = match &compressed {
            Some(packed) => (Codec::Zstd, packed),
            None => (Codec::Raw, raw),
        };
        check_len(tag, index, stored.len(), self.limits.max_chunk_stored_len)?;
        self.out.write_all(stored)?;
        self.hasher.update(stored);
        let info = ChunkInfo {
            tag,
            index,
            version,
            codec,
            offset: self.pos,
            stored_len: stored.len() as u64,
            raw_len: raw.len() as u64,
            stored_digest: xxh3_64(stored),
            raw_digest,
        };
        self.pos += info.stored_len;
        self.chunks.push(info);
        Ok(self.chunks.last().expect("just pushed"))
    }

    /// Chunks written so far.
    pub fn chunks(&self) -> &[ChunkInfo] {
        &self.chunks
    }

    /// Writes the manifest and footer, flushes, and returns the writer.
    pub fn finish(mut self) -> Result<Finished<W>, PersistError> {
        let manifest = encode_manifest(&self.chunks);
        let manifest_offset = self.pos;
        self.out.write_all(&manifest)?;
        self.hasher.update(&manifest);
        let manifest_len = manifest.len() as u64;
        let body_digest = self.hasher.digest();
        let file_len = manifest_offset + manifest_len + FOOTER_LEN as u64;
        let footer = encode_footer(&Footer {
            manifest_offset,
            manifest_len,
            file_len,
            manifest_digest: xxh3_64(&manifest),
            body_digest,
        });
        self.out.write_all(&footer)?;
        self.out.flush()?;
        Ok(Finished {
            out: self.out,
            file_len,
            body_digest,
            chunks: self.chunks,
        })
    }
}

/// A snapshot that has been durably published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Published {
    /// Final location of the file.
    pub path: PathBuf,
    /// Size of the file.
    pub file_len: u64,
    /// Digest of everything before the footer.
    pub body_digest: u64,
    /// The manifest as written.
    pub chunks: Vec<ChunkInfo>,
}

fn check_count(count: u64, limits: &Limits) -> Result<(), PersistError> {
    if count > u64::from(limits.max_chunks) {
        return Err(PersistError::TooManyChunks {
            count,
            max: limits.max_chunks,
        });
    }
    Ok(())
}

fn check_len(tag: SectionTag, index: u32, len: usize, max: u64) -> Result<(), PersistError> {
    let len = len as u64;
    if len > max {
        return Err(PersistError::ChunkTooLarge {
            tag,
            index,
            len,
            max,
        });
    }
    Ok(())
}

/// Refuses what the limits do not allow, as far as that shows before compressing.
fn check_sections(sections: &[SectionData], limits: &Limits) -> Result<(), PersistError> {
    check_count(sections.len() as u64, limits)?;
    for s in sections {
        check_len(s.tag, s.index, s.bytes.len(), limits.max_chunk_raw_len)?;
    }
    Ok(())
}

/// Writes a complete snapshot to `dir/file_name` crash-safely, within [`Limits::default`].
///
/// Too many chunks, or one too large, are refused before anything is on disk. The bytes then go
/// to a uniquely named temporary file in the same directory, which is flushed, synced, and read
/// back and checked in full ([`SnapshotReader::verify_all`]) before being renamed, without
/// replacing anything, to its final name: a file that fails its check never has that name
/// ([`PersistError::FailedCheck`]). An existing file is never overwritten: publishing to a taken
/// name fails with [`PersistError::AlreadyExists`]. If the process dies part-way, only an
/// ignorable `.tmp-*.part` file remains.
///
/// The check reads through the operating system, whose memory may still hold the bytes, so it
/// does not show that the disk took them. Nor does it look inside a section: only the engine can
/// tell whether that decodes.
pub fn publish_file(
    dir: &Path,
    file_name: &str,
    info: &SnapshotInfo,
    sections: &[SectionData],
    zstd_level: i32,
) -> Result<Published, PersistError> {
    publish_within(
        dir,
        file_name,
        info,
        sections,
        zstd_level,
        &Limits::default(),
        None,
    )
}

/// What an engine says of a finished file before it is named, given its temporary path: whether
/// it would load it, and if not, why.
pub type LoadCheck<'a> = &'a dyn Fn(&Path) -> Result<(), String>;

/// [`publish_file`] within the given limits, and past the engine's own check when it has one.
pub(crate) fn publish_within(
    dir: &Path,
    file_name: &str,
    info: &SnapshotInfo,
    sections: &[SectionData],
    zstd_level: i32,
    limits: &Limits,
    loads: Option<LoadCheck<'_>>,
) -> Result<Published, PersistError> {
    let final_path = dir.join(file_name);
    if final_path.exists() {
        return Err(PersistError::AlreadyExists { path: final_path });
    }
    check_sections(sections, limits)?;
    let written = write_temp(dir, info, sections, zstd_level, limits)?;
    check_and_name(written, final_path, limits, loads)
}

/// A complete snapshot under a temporary name, synced but not yet checked. Dropping it removes
/// the file.
pub(crate) struct WrittenTemp {
    pub(crate) temp: NamedTempFile,
    file_len: u64,
    body_digest: u64,
    chunks: Vec<ChunkInfo>,
}

pub(crate) fn write_temp(
    dir: &Path,
    info: &SnapshotInfo,
    sections: &[SectionData],
    zstd_level: i32,
    limits: &Limits,
) -> Result<WrittenTemp, PersistError> {
    let mut temp = tempfile::Builder::new()
        .prefix(".tmp-")
        .suffix(".part")
        .tempfile_in(dir)?;
    let mut writer = SnapshotWriter::new(BufWriter::new(temp.as_file_mut()), info)?;
    writer.set_zstd_level(zstd_level);
    writer.set_limits(*limits);
    for s in sections {
        writer.add_chunk(s.tag, s.index, s.version, &s.bytes, s.compression)?;
    }
    let Finished {
        out,
        file_len,
        body_digest,
        chunks,
    } = writer.finish()?;
    out.into_inner()
        .map_err(|e| PersistError::Io(e.into_error()))?;
    temp.as_file().sync_all()?;
    Ok(WrittenTemp {
        temp,
        file_len,
        body_digest,
        chunks,
    })
}

/// Reads a written snapshot back in full, asks the engine whether it loads if it has a say, and
/// only then gives it its name.
pub(crate) fn check_and_name(
    written: WrittenTemp,
    final_path: PathBuf,
    limits: &Limits,
    loads: Option<LoadCheck<'_>>,
) -> Result<Published, PersistError> {
    let WrittenTemp {
        temp,
        file_len,
        body_digest,
        chunks,
    } = written;
    SnapshotReader::new(BufReader::new(temp.as_file()), *limits)
        .and_then(|mut reader| reader.verify_all())
        .map_err(|e| PersistError::FailedCheck { cause: Box::new(e) })?;
    if let Some(loads) = loads {
        loads(temp.path()).map_err(|why| PersistError::Refused { why })?;
    }
    temp.persist_noclobber(&final_path).map_err(|e| {
        if e.error.kind() == std::io::ErrorKind::AlreadyExists {
            PersistError::AlreadyExists {
                path: final_path.clone(),
            }
        } else {
            PersistError::Io(e.error)
        }
    })?;
    if let Some(dir) = final_path.parent() {
        sync_dir(dir);
    }
    Ok(Published {
        path: final_path,
        file_len,
        body_digest,
        chunks,
    })
}

/// Makes the rename itself durable where the platform allows it.
#[cfg(unix)]
fn sync_dir(dir: &Path) {
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
}

/// Windows has no directory sync through std. The file itself was synced before the rename, and
/// older generations stay valid if the rename is lost.
#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generations::{SaveDir, SaveKind};

    const NOISE: SectionTag = SectionTag::new("noise");

    fn info() -> SnapshotInfo {
        SnapshotInfo::new(*b"TESTENG\0", 1, [9; 16])
    }

    fn sections() -> Vec<SectionData> {
        let bytes = (0..20_000u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
            .collect();
        vec![SectionData::new(NOISE, 0, 1, bytes, Compression::Raw)]
    }

    fn write(saves: &SaveDir) -> WrittenTemp {
        write_temp(saves.path(), &info(), &sections(), 1, &Limits::default()).expect("written")
    }

    /// A file changed, as the system reads it, between the writing and the naming.
    #[test]
    fn a_file_damaged_before_it_is_named_never_takes_a_saves_name_or_place() {
        let dir = tempfile::tempdir().expect("tempdir");
        let saves = SaveDir::create(dir.path(), "save").expect("save dir");
        let older: Vec<Published> = (0..2)
            .map(|_| {
                saves
                    .publish(SaveKind::Autosave, &mut info(), &sections())
                    .expect("older save")
            })
            .collect();
        let before = saves.scan().expect("scan");
        assert_eq!(before.len(), 2);

        type Damage = fn(&mut Vec<u8>);
        let damages: [(&str, Damage); 4] = [
            ("a byte of a chunk", |b| b[HEADER_LEN + 7000] ^= 1),
            ("a page of zeroes", |b| b[8192..12_288].fill(0)),
            ("the end lost", |b| b.truncate(b.len() - 100)),
            ("nothing kept", Vec::clear),
        ];
        for (what, damage) in damages {
            let written = write(&saves);
            let temp_path = written.temp.path().to_owned();
            let mut bytes = std::fs::read(&temp_path).expect("temp file");
            damage(&mut bytes);
            std::fs::write(&temp_path, &bytes).expect("damage");

            let next = saves.next_generation().expect("scan");
            let final_path = saves.path().join(saves.file_name(next, SaveKind::Autosave));
            let refused = check_and_name(written, final_path.clone(), &Limits::default(), None);
            let Err(e @ PersistError::FailedCheck { .. }) = refused else {
                panic!("{what}: not refused as a failed check: {refused:?}");
            };
            assert!(e.to_string().contains("was not kept"), "{what}: {e}");
            assert!(!final_path.exists(), "{what}: the bad file has a name");
            assert!(!temp_path.exists(), "{what}: the bad file was left behind");

            // Pruning to two finds the same two saves, and each still loads.
            let pruned = saves.prune(SaveKind::Autosave, 2).expect("prune");
            assert!(pruned.is_empty(), "{what}: pushed out {pruned:?}");
            assert_eq!(saves.scan().expect("scan"), before, "{what}");
            for save in &older {
                SnapshotReader::open_file(&save.path, Limits::default())
                    .and_then(|mut r| r.verify_all())
                    .expect("an older save still loads");
            }
        }

        // The same file, undamaged, is named.
        let written = write(&saves);
        let whole = saves.path().join("whole.save");
        let named = check_and_name(written, whole, &Limits::default(), None)
            .expect("a whole file is named");
        assert!(named.path.exists());
    }

    /// A whole file the engine would not load is given no name either.
    #[test]
    fn a_file_its_engine_would_not_load_never_takes_a_saves_name_or_place() {
        let dir = tempfile::tempdir().expect("tempdir");
        let saves = SaveDir::create(dir.path(), "save").expect("save dir");
        let publish = |loads: LoadCheck<'_>| {
            saves.publish_checked(SaveKind::Autosave, &mut info(), &sections(), loads)
        };
        // The engine is shown the whole file, before it has its name.
        let seen = |path: &Path| {
            assert!(saves.scan().expect("scan").is_empty(), "named already");
            SnapshotReader::open_file(path, Limits::default())
                .and_then(|mut r| r.verify_all())
                .map_err(|e| e.to_string())
        };
        publish(&seen).expect("a file that loads is kept");
        let before = saves.scan().expect("scan");
        assert_eq!(before.len(), 1);

        let refused = publish(&|_| Err("a bank of no shape".to_owned()));
        let Err(e @ PersistError::Refused { .. }) = refused else {
            panic!("not refused: {refused:?}");
        };
        assert!(e.to_string().contains("a bank of no shape"), "{e}");
        assert!(e.to_string().contains("was not kept"), "{e}");
        assert!(saves.stray_temp_files().expect("scan").is_empty());
        let pruned = saves.prune(SaveKind::Autosave, 1).expect("prune");
        assert!(pruned.is_empty(), "pushed out {pruned:?}");
        assert_eq!(saves.scan().expect("scan"), before);

        // The one spared stays however old it is, and counts among those kept.
        let first = before[0].path.clone();
        for _ in 0..3 {
            publish(&|_| Ok(())).expect("a file that loads is kept");
        }
        let removed = saves
            .prune_sparing(SaveKind::Autosave, 2, Some(&first))
            .expect("prune");
        assert_eq!(removed.len(), 2, "{removed:?}");
        let left = saves.scan().expect("scan");
        let numbers: Vec<u64> = left.iter().map(|g| g.generation).collect();
        assert_eq!((left.len(), &left[0].path), (2, &first), "{numbers:?}");
        assert_eq!(numbers, [1, 4]);
    }
}

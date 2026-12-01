"""Read and rewrite packed files in an Electron ASAR archive."""

from __future__ import annotations

from collections.abc import Iterator, Mapping
from contextlib import contextmanager
from copy import deepcopy
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat
import struct
from typing import BinaryIO

_PREFIX = struct.Struct("<4I")
_MAX_HEADER = 32 * 1024 * 1024
_MAX_ENTRY = 64 * 1024 * 1024
_MAX_BLOCK = 16 * 1024 * 1024
_MAX_POSITION = (1 << 53) - 1
_COPY_CHUNK = 4 * 1024 * 1024
_DIGEST = re.compile(r"[0-9a-f]{64}")
_DECIMAL = re.compile(r"[0-9]{1,16}")


class AsarError(ValueError):
    """An ASAR has invalid metadata or its contents no longer match."""


def _read_exact(file: BinaryIO, size: int) -> bytes:
    data = file.read(size)
    if len(data) != size:
        raise AsarError("Truncated ASAR")
    return data


def _reject_duplicate_keys(pairs: list[tuple[str, object]]) -> dict:
    node: dict = {}
    for key, value in pairs:
        if key in node:
            raise AsarError("Duplicate ASAR header key")
        node[key] = value
    return node


def _reject_constant(value: str) -> None:
    raise AsarError(f"Invalid JSON constant in ASAR header: {value}")


def _identity(info: os.stat_result) -> tuple[int, int, int, int, int]:
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns


def _packed_entries(nodes: dict, payload_size: int) -> dict[str, dict]:
    packed: dict[str, dict] = {}
    remaining = [("", nodes)]
    while remaining:
        prefix, children = remaining.pop()
        for name, node in children.items():
            if not name or name in {".", ".."} or "/" in name or "\0" in name:
                raise AsarError("Invalid ASAR entry name")
            path = prefix + name
            if not isinstance(node, dict):
                raise AsarError(f"Invalid ASAR entry: {path}")
            if "files" in node:
                if not isinstance(node["files"], dict) or "offset" in node or "link" in node:
                    raise AsarError(f"Invalid ASAR directory: {path}")
                remaining.append((path + "/", node["files"]))
                continue
            unpacked = node.get("unpacked", False)
            if type(unpacked) is not bool:
                raise AsarError(f"Invalid ASAR unpacked flag: {path}")
            if "link" in node:
                if not isinstance(node["link"], str) or not node["link"]:
                    raise AsarError(f"Invalid ASAR link: {path}")
                continue
            if unpacked:
                continue
            offset, length = node.get("offset"), node.get("size")
            if (
                not isinstance(offset, str)
                or not _DECIMAL.fullmatch(offset)
                or type(length) is not int
                or length < 0
                or int(offset) + length > payload_size
            ):
                raise AsarError(f"Invalid packed ASAR range: {path}")
            packed[path] = node
    return packed


def _integrity(node: dict, path: str) -> dict:
    entry = node.get("integrity")
    if not isinstance(entry, dict) or entry.get("algorithm") != "SHA256":
        raise AsarError(f"Missing or unsupported SHA256 integrity: {path}")
    block_size, digest, blocks = (entry.get(key) for key in ("blockSize", "hash", "blocks"))
    if (
        type(block_size) is not int
        or not 0 < block_size <= _MAX_BLOCK
        or not isinstance(digest, str)
        or not _DIGEST.fullmatch(digest)
        or not isinstance(blocks, list)
        or len(blocks) != max(1, (node["size"] + block_size - 1) // block_size)
        or any(not isinstance(block, str) or not _DIGEST.fullmatch(block) for block in blocks)
    ):
        raise AsarError(f"Invalid ASAR integrity metadata: {path}")
    return entry


def _verify(file: BinaryIO, length: int, integrity: dict, path: str) -> None:
    total = sha256()
    for expected in integrity["blocks"]:
        chunk = _read_exact(file, min(length, integrity["blockSize"]))
        length -= len(chunk)
        if sha256(chunk).hexdigest() != expected:
            raise AsarError(f"ASAR block hash mismatch: {path}")
        total.update(chunk)
    if total.hexdigest() != integrity["hash"]:
        raise AsarError(f"ASAR file hash mismatch: {path}")


def _replacement_integrity(data: bytes, previous: dict) -> dict:
    size = previous["blockSize"]
    view = memoryview(data)
    hashes = [sha256(view[start : start + size]).hexdigest() for start in range(0, len(view), size)]
    digest = sha256(view).hexdigest()
    return {**previous, "hash": digest, "blocks": hashes or [digest]}


class Archive:
    """Inspect an archive or create a verified replacement at a fresh path."""

    def __init__(self, path: Path):
        self.path = Path(path).absolute()
        with self.path.open("rb") as source:
            info = os.fstat(source.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size > _MAX_POSITION:
                raise AsarError("Invalid ASAR file size or type")
            self._source_identity = _identity(info)
            outer, header_size, payload_size, text_size = _PREFIX.unpack(
                _read_exact(source, _PREFIX.size)
            )
            padding = (-text_size) % 4
            if (
                outer != 4
                or header_size != 8 + text_size + padding
                or payload_size != header_size - 4
                or not 0 < header_size <= _MAX_HEADER
                or 8 + header_size > info.st_size
            ):
                raise AsarError("Invalid ASAR pickle header")
            self._payload_offset = 8 + header_size
            self._payload_size = info.st_size - self._payload_offset
            header = _read_exact(source, text_size)
            if _read_exact(source, padding) != bytes(padding):
                raise AsarError("Invalid ASAR header padding")
            self._check_source(source)

        self._header_bytes = header
        self.header_digest = sha256(header).hexdigest()
        try:
            self._header = json.loads(
                header.decode("utf-8"),
                object_pairs_hook=_reject_duplicate_keys,
                parse_constant=_reject_constant,
            )
        except (UnicodeError, json.JSONDecodeError, RecursionError) as error:
            raise AsarError("Invalid ASAR JSON header") from error
        if not isinstance(self._header, dict) or not isinstance(self._header.get("files"), dict):
            raise AsarError("ASAR header has no file index")
        self._packed = _packed_entries(self._header["files"], self._payload_size)

    def _check_source(self, source: BinaryIO) -> None:
        if _identity(os.fstat(source.fileno())) != self._source_identity:
            raise AsarError("ASAR source changed during inspection")

    @contextmanager
    def _open_source(self) -> Iterator[BinaryIO]:
        with self.path.open("rb") as source:
            self._check_source(source)
            yield source

    def paths(self) -> Iterator[str]:
        """List packed paths. Unpacked files and links are left to Electron."""
        return iter(self._packed)

    def _entry(self, path: str) -> dict:
        try:
            node = self._packed[path]
        except KeyError as error:
            raise AsarError(f"ASAR path is not a packed file: {path}") from error
        if node["size"] > _MAX_ENTRY:
            raise AsarError(f"ASAR entry exceeds the read limit: {path}")
        return node

    def _seek_entry(self, source: BinaryIO, node: dict) -> None:
        source.seek(self._payload_offset + int(node["offset"]))

    def read(self, relative_path: str) -> bytes:
        """Read bytes from a single packed file."""
        node = self._entry(relative_path)
        with self._open_source() as source:
            self._seek_entry(source, node)
            data = _read_exact(source, node["size"])
            self._check_source(source)
            return data

    def rewrite(self, destination: Path, replacements: Mapping[str, bytes]) -> str:
        """Verify replacement targets, then write a new archive exclusively."""
        destination = Path(destination)
        replacement_items = tuple(replacements.items())
        with self._open_source() as source:
            header = deepcopy(self._header) if replacement_items else self._header
            target_nodes = _packed_entries(header["files"], self._payload_size) if replacement_items else {}
            next_offset = self._payload_size
            for path, data in replacement_items:
                original = self._entry(path)
                if not isinstance(data, bytes) or len(data) > _MAX_ENTRY:
                    raise AsarError(f"Invalid ASAR replacement data or size: {path}")
                old_integrity = _integrity(original, path)
                self._seek_entry(source, original)
                _verify(source, original["size"], old_integrity, path)
                target_nodes[path].update(
                    offset=str(next_offset),
                    size=len(data),
                    integrity=_replacement_integrity(data, old_integrity),
                )
                next_offset += len(data)

            serialized = self._header_bytes
            if replacement_items:
                try:
                    serialized = json.dumps(
                        header, separators=(",", ":"), allow_nan=False
                    ).encode("utf-8")
                except (ValueError, RecursionError) as error:
                    raise AsarError("Invalid output ASAR header") from error
            padding = (-len(serialized)) % 4
            header_size = 8 + len(serialized) + padding
            if header_size > _MAX_HEADER or 8 + header_size + next_offset > _MAX_POSITION:
                raise AsarError("Output ASAR exceeds its size limit")
            prefix = _PREFIX.pack(4, header_size, header_size - 4, len(serialized))

            source.seek(self._payload_offset)
            output = destination.open("xb")
            created = os.fstat(output.fileno())
            try:
                with output:
                    output.write(prefix)
                    output.write(serialized)
                    output.write(bytes(padding))
                    remaining = self._payload_size
                    while remaining:
                        data = _read_exact(source, min(remaining, _COPY_CHUNK))
                        output.write(data)
                        remaining -= len(data)
                    for _, data in replacement_items:
                        output.write(data)
                    output.flush()
                    os.fsync(output.fileno())
                    self._check_source(source)
            except BaseException:
                try:
                    current = destination.lstat()
                    if (current.st_dev, current.st_ino) == (created.st_dev, created.st_ino):
                        destination.unlink()
                except FileNotFoundError:
                    pass
                raise

        return sha256(serialized).hexdigest()

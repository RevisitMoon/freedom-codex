from __future__ import annotations

from hashlib import sha256
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

from freedom_codex.asar import Archive, AsarError


def integrity(data: bytes) -> dict:
    digest = sha256(data).hexdigest()
    blocks = [sha256(data[i : i + 3]).hexdigest() for i in range(0, len(data), 3)]
    return {"algorithm": "SHA256", "hash": digest, "blockSize": 3, "blocks": blocks or [digest]}


def encode(header: bytes, payload: bytes) -> bytes:
    padding = bytes((-len(header)) % 4)
    record_size = len(header) + len(padding)
    return struct.pack("<4I", 4, record_size + 8, record_size + 4, len(header)) + header + padding + payload


def decode(path: Path) -> tuple[bytes, bytes]:
    data = path.read_bytes()
    _, header_size, _, text_size = struct.unpack_from("<4I", data)
    return data[16 : 16 + text_size], data[8 + header_size :]


class AsarTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.source = Path(directory.name) / "stock.asar"
        self.destination = Path(directory.name) / "patched.asar"
        self.payload = b"abcdef++data!"
        self.header = {
            "metadata": {"version": 3},
            "files": {
                "root.js": {
                    "size": 6,
                    "offset": "0",
                    "executable": True,
                    "integrity": dict(integrity(b"abcdef"), anotherField="keep"),
                },
                "external": {"unpacked": True, "size": 10, "extra": "keep"},
                "alias": {"link": "folder/data.js"},
                "folder": {
                    "files": {"data.js": {"size": 4, "offset": "8", "integrity": integrity(b"data")}},
                },
            },
        }
        self.write_source()

    def write_source(self):
        serialized = json.dumps(self.header).encode()
        self.source.write_bytes(encode(serialized, self.payload))

    def test_rewrite_retains_payload_and_unmodified_metadata(self):
        archive = Archive(self.source)
        self.assertEqual(set(archive.paths()), {"root.js", "folder/data.js"})
        self.assertEqual(archive.read("root.js"), b"abcdef")
        digest = archive.rewrite(self.destination, {"root.js": b""})
        new_archive = Archive(self.destination)
        self.assertEqual(new_archive.header_digest, digest)
        self.assertEqual(new_archive.read("root.js"), b"")
        self.assertEqual(new_archive.read("folder/data.js"), b"data")
        new_header_bytes, new_payload = decode(self.destination)
        self.assertEqual(new_payload, self.payload)
        new_header = json.loads(new_header_bytes)
        expected = self.header
        target = expected["files"]["root.js"]
        target.update(
            size=0,
            offset=str(len(self.payload)),
            integrity=dict(integrity(b""), anotherField="keep"),
        )
        self.assertEqual(new_header, expected)
        self.assertEqual(archive.read("root.js"), b"abcdef")

    def test_rewrite_appends_targets_without_repacking_other_entries(self):
        archive = Archive(self.source)
        archive.rewrite(self.destination, {"root.js": b"longer text", "folder/data.js": b"123"})
        patched = Archive(self.destination)
        self.assertEqual(patched.read("root.js"), b"longer text")
        self.assertEqual(patched.read("folder/data.js"), b"123")
        _, payload = decode(self.destination)
        self.assertEqual(payload, self.payload + b"longer text123")

    def test_rewrite_rejects_mismatched_integrity_before_creating_destination(self):
        self.payload = b"corrupt!" + self.payload[8:]
        self.write_source()
        with self.assertRaisesRegex(AsarError, "block hash mismatch"):
            Archive(self.source).rewrite(self.destination, {"root.js": b"replacement"})
        self.assertFalse(self.destination.exists())

    def test_rewrite_will_not_follow_links_or_replace_an_existing_destination(self):
        archive = Archive(self.source)
        for path in ("external", "alias"):
            with self.subTest(path=path), self.assertRaisesRegex(AsarError, "not a packed file"):
                archive.rewrite(self.destination, {path: b"replacement"})
        self.destination.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            archive.rewrite(self.destination, {"root.js": b"replacement"})
        self.assertEqual(self.destination.read_bytes(), b"keep")

    def test_bad_index_range_and_duplicate_keys_are_rejected(self):
        self.header["files"]["root.js"]["offset"] = "999999999"
        self.write_source()
        with self.assertRaisesRegex(AsarError, "Invalid packed ASAR range"):
            Archive(self.source)
        self.source.write_bytes(encode(b'{"files":{},"files":{}}', b""))
        with self.assertRaisesRegex(AsarError, "Duplicate ASAR header key"):
            Archive(self.source)

    def test_failed_write_removes_its_own_destination(self):
        archive = Archive(self.source)
        with patch("freedom_codex.asar.os.fsync", side_effect=OSError("test fsync failure")):
            with self.assertRaisesRegex(OSError, "test fsync failure"):
                archive.rewrite(self.destination, {"root.js": b"replacement"})
        self.assertFalse(self.destination.exists())

    def test_a_rewrite_without_replacements_keeps_exact_archive_bytes(self):
        archive = Archive(self.source)
        self.assertEqual(archive.rewrite(self.destination, {}), archive.header_digest)
        self.assertEqual(self.destination.read_bytes(), self.source.read_bytes())

    def test_invalid_unpack_flag_is_rejected(self):
        self.header["files"]["root.js"]["unpacked"] = "true"
        self.write_source()
        with self.assertRaisesRegex(AsarError, "Invalid ASAR unpacked flag"):
            Archive(self.source)

    def test_detects_source_change_after_open(self):
        archive = Archive(self.source)
        with self.source.open("ab") as file:
            file.write(b"change")
        with self.assertRaisesRegex(AsarError, "source changed"):
            archive.read("root.js")


if __name__ == "__main__":
    unittest.main()

"""Keep ASAR integrity and embedded macOS signatures consistent on a staged copy."""

from __future__ import annotations

import hashlib
import plistlib
import struct
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from .asar import Archive


CODESIGN = "/usr/bin/codesign"
FRAMEWORKS = Path("Contents/Frameworks")
ELECTRON = FRAMEWORKS / "Codex Framework.framework"
SPARKLE = FRAMEWORKS / "Sparkle.framework"
RESOURCE = "Resources/app.asar"
PLIST = Path("Contents/Info.plist")
CLI = Path("Contents/Resources/codex-cli/CodexCLI.app")
SERVICE = ELECTRON / "Helpers/Codex (Service).app"
COMPUTER_USE = Path("Contents/Resources/cua_node/lib/node_modules/@oai/sky/Codex Computer Use.app")
APPLE_SIGNATURE = 'anchor apple generic and certificate leaf[subject.OU] = "2DC432GLL2"'
BUNDLE_ONLY_ENTITLEMENTS = {"com.apple.application-identifier", "keychain-access-groups"}
MACHO64_ARM = (0xFEEDFACF, 0x0100000C)
LC_SEGMENT_64 = 0x19


def code_info(path: Path, *options: str) -> subprocess.CompletedProcess:
    result = subprocess.run([CODESIGN, *options, path], capture_output=True)
    if result.returncode:
        reason = result.stderr.decode(errors="replace").strip()
        raise ValueError(f"codesign failed for {path.name}: {reason}")
    return result


def integrity_payload(header: str) -> bytes:
    return hashlib.sha256(f"{RESOURCE}SHA256{header}".encode("ascii")).digest()


def framework_slot(path: Path) -> int:
    locations = []
    with path.open("rb") as binary:
        header = binary.read(32)
        if len(header) != 32:
            raise ValueError("Truncated Framework header.")
        magic, cpu, _, _, count, length, _, _ = struct.unpack("<8I", header)
        if (magic, cpu) != MACHO64_ARM or not 8 * count <= length <= 128 * 1024:
            raise ValueError("Unexpected Framework architecture or command table.")
        commands = binary.read(length)
        if len(commands) != length:
            raise ValueError("Truncated Framework command table.")
        start = 0
        for _ in range(count):
            if start + 8 > length:
                raise ValueError("Truncated Framework load command.")
            command, size = struct.unpack_from("<II", commands, start)
            if size < 8 or start + size > length:
                raise ValueError("Invalid Framework command size.")
            if command == LC_SEGMENT_64:
                if size < 72:
                    raise ValueError("Truncated Framework segment.")
                sections = struct.unpack_from("<I", commands, start + 64)[0]
                if 72 + 80 * sections != size:
                    raise ValueError("Invalid Framework section table.")
                for section in range(start + 72, start + size, 80):
                    name, segment, _, size_bytes, offset = struct.unpack_from("<16s16sQQI", commands, section)
                    if name.rstrip(b"\0") == b"__asar_integrity" and segment.rstrip(b"\0") == b"__DATA_CONST":
                        if size_bytes != 66 or offset + size_bytes > path.stat().st_size:
                            raise ValueError("Unexpected Framework ASAR integrity section size.")
                        locations.append(offset)
            start += size
        if start != length or len(locations) != 1:
            raise ValueError("Expected exactly one Framework ASAR integrity section.")
    return locations[0]


def framework_binary(app: Path) -> Path:
    return app / ELECTRON / "Codex Framework"


def check_slot(binary: Path, header: str) -> int:
    offset = framework_slot(binary)
    with binary.open("rb") as stream:
        stream.seek(offset)
        slot = stream.read(66)
    if slot[32:34] != b"\1\1" or slot[34:] != integrity_payload(header):
        raise ValueError("Framework integrity differs from the expected archive header.")
    return offset + 34


def read_integrity(app: Path) -> tuple[dict, dict]:
    plist = plistlib.loads((app / PLIST).read_bytes())
    entries = plist.get("ElectronAsarIntegrity")
    if not isinstance(entries, dict) or set(entries) != {RESOURCE}:
        raise ValueError("Unexpected ASAR integrity entries in Info.plist.")
    entry = entries[RESOURCE]
    if not isinstance(entry, dict) or entry.get("algorithm") != "SHA256" or not isinstance(entry.get("hash"), str):
        raise ValueError("Unexpected ASAR integrity hash format.")
    return plist, entry


def verify_bundle(app: Path, *, original: bool) -> None:
    _, entry = read_integrity(app)
    expected = Archive(app / "Contents" / RESOURCE).header_digest
    if entry["hash"] != expected:
        raise ValueError("Info.plist ASAR integrity does not match the archive header.")
    check_slot(framework_binary(app), expected)
    if original:
        code_info(app, "--verify", "--deep", "--strict", "-R=" + APPLE_SIGNATURE)
    else:
        code_info(app, "--verify", "--deep", "--strict")
        identity = code_info(app, "-dv").stderr
        if b"Signature=adhoc" not in identity.splitlines():
            raise ValueError("Expected an ad-hoc signature on the patched outer app.")
    for component in (CLI, SERVICE, COMPUTER_USE):
        code_info(app / component, "--verify", "--strict", "-R=" + APPLE_SIGNATURE)


def resign(path: Path, temporary: Path, *, electron_process: bool = False, root: bool = False) -> None:
    args = ["--force", "--sign", "-", "--timestamp=none", "--preserve-metadata=identifier,flags"]
    extracted = code_info(path, "-d", "--entitlements", ":-").stdout
    if extracted or electron_process:
        entitlements = plistlib.loads(extracted) if extracted else {}
        if root:
            entitlements = {
                key: value for key, value in entitlements.items()
                if not key.startswith("com.apple.developer.") and key not in BUNDLE_ONLY_ENTITLEMENTS
            }
        if electron_process:
            entitlements["com.apple.security.cs.disable-library-validation"] = True
        entitlements_file = temporary / "entitlements.plist"
        entitlements_file.write_bytes(plistlib.dumps(entitlements))
        args.extend(["--entitlements", str(entitlements_file)])
    code_info(path, *args)


def sign_changed_tree(app: Path, temporary: Path) -> None:
    electron = app / ELECTRON
    helpers = sorted((electron / "Helpers").glob("*.app"))
    if app / SERVICE not in helpers or len(helpers) != 8:
        raise ValueError("Unexpected Electron helper set.")
    sparkle = (app / SPARKLE / "Versions/Current").resolve(strict=True)
    if not sparkle.is_relative_to(app):
        raise ValueError("Sparkle resolves outside the staged App.")
    for child in ("XPCServices/Downloader.xpc", "XPCServices/Installer.xpc", "Autoupdate", "Updater.app"):
        resign(sparkle / child, temporary)
    resign(app / SPARKLE, temporary)
    for helper in helpers:
        if helper != app / SERVICE:
            if helper.is_symlink():
                raise ValueError("Unexpected symbolic link at an Electron helper.")
            resign(helper, temporary, electron_process=True)
    resign(electron, temporary)
    resign(app, temporary, electron_process=True, root=True)


def finalize_bundle(app: Path, original_header_digest: str, new_header_digest: str) -> None:
    app = app.resolve(strict=True)
    if not app.is_relative_to("/private/tmp") or app.suffix != ".app":
        raise ValueError("Sign only a staged App under /private/tmp.")
    plist, entry = read_integrity(app)
    if entry["hash"] != original_header_digest:
        raise ValueError("Original Info.plist ASAR fingerprint does not match.")
    if Archive(app / "Contents" / RESOURCE).header_digest != new_header_digest:
        raise ValueError("Staged ASAR does not match the expected new header.")
    binary = framework_binary(app)
    if not binary.resolve(strict=True).is_relative_to(app):
        raise ValueError("Framework binary resolves outside the staged App.")
    offset = check_slot(binary, original_header_digest)
    with binary.open("r+b") as stream:
        stream.seek(offset)
        stream.write(integrity_payload(new_header_digest))
    entry["hash"] = new_header_digest
    (app / PLIST).write_bytes(plistlib.dumps(plist, sort_keys=False))
    with TemporaryDirectory(prefix="freedom-codex-sign-", dir=app.parent) as directory:
        sign_changed_tree(app, Path(directory))

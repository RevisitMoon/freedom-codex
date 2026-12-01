"""Prepare, install, and restore build-specific patches without changing profiles."""

from __future__ import annotations

import argparse
import ctypes
import fcntl
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import stat
import subprocess
import sys
import tempfile
from contextlib import contextmanager

from . import __version__
from .asar import Archive
from .macos import finalize_bundle, verify_bundle
from .speed import speed_replacements


VERSION = "26.1120.50957"
BUILD = "30866"
BUNDLE_ID = "com.openai.codex"
BUNDLE_KEY = f"{VERSION}-{BUILD}"
STOCK_SHA256 = "c6488597167abbbeff5a2422cdbe63f7466143b9770a224c9bc6ac2168631f13"
PREVIOUS_REPAIR_SHA256 = "d2a8e993e9a6a6a570bcf78eefb169b11af569c982d1efda8a580a96c0dba0b0"
ARCHIVE = Path("Contents/Resources/app.asar")
DEFAULT_APP = Path("/Applications/ChatGPT.app")
RENAME_SWAP = 0x00000002
RENAME_EXCL = 0x00000004


def fingerprint(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def decode_app(app: Path) -> tuple[str, str, str]:
    if app.is_symlink() or not app.is_dir() or app.suffix != ".app":
        raise ValueError(f"Expected an existing nonsymlink app bundle: {app}")
    with (app / "Contents/Info.plist").open("rb") as stream:
        info = plistlib.load(stream)
    return (
        str(info.get("CFBundleShortVersionString", "")),
        str(info.get("CFBundleVersion", "")),
        str(info.get("CFBundleIdentifier", "")),
    )


def require_platform() -> None:
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise ValueError("This patch supports Apple Silicon macOS only.")


def require_target(app: Path) -> None:
    if decode_app(app) != (VERSION, BUILD, BUNDLE_ID):
        raise ValueError(f"Only {BUNDLE_ID} {VERSION} (build {BUILD}) is supported.")


def verify_source(app: Path) -> None:
    require_target(app)
    if fingerprint(app / ARCHIVE) != STOCK_SHA256:
        raise ValueError("Source ASAR is different from the supported, signed original.")
    verify_bundle(app, original=True)


def copy_bundle(source: Path, output: Path) -> None:
    if output.is_symlink() or output.exists():
        raise FileExistsError(output)
    subprocess.run(["/bin/cp", "-cR", source, output], check=True)


def build_bundle(source: Path, directory: Path) -> tuple[Path, str, int]:
    verify_source(source)
    staged = directory / "ChatGPT.app"
    copy_bundle(source, staged)
    verify_source(staged)
    archive = Archive(staged / ARCHIVE)
    replacements = speed_replacements(archive)
    if not replacements:
        raise ValueError("No verified Speed rules matched.")
    rewritten = directory / "app.asar"
    new_digest = archive.rewrite(rewritten, replacements)
    archive_mode = stat.S_IMODE((staged / ARCHIVE).stat().st_mode)
    os.chmod(rewritten, archive_mode)
    os.replace(rewritten, staged / ARCHIVE)
    finalize_bundle(staged, archive.header_digest, new_digest)
    verify_bundle(staged, original=False)
    return staged, fingerprint(staged / ARCHIVE), len(replacements)


def rename_atomically(first: Path, second: Path, flag: int) -> None:
    if first.parent.stat().st_dev != second.parent.stat().st_dev:
        raise ValueError("Atomic replacement requires the App and its backup on the same volume.")
    rename = ctypes.CDLL(None, use_errno=True).renamex_np
    rename.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint)
    rename.restype = ctypes.c_int
    if rename(os.fsencode(first), os.fsencode(second), flag) != 0:
        error = ctypes.get_errno()
        raise OSError(error, os.strerror(error), str(first), None, str(second))


def require_stopped(app: Path) -> None:
    listing = subprocess.check_output(["/bin/ps", "-axo", "comm="], text=True)
    prefix = str(app) + "/"
    # The staged replacement retains this executable and its support files.
    retained = str(app / "Contents/Resources/cua_node/bin/node_repl")
    if any(row.startswith(prefix) and row != retained for row in map(str.strip, listing.splitlines())):
        raise ValueError("Quit the selected ChatGPT app fully before swapping bundles.")


def storage(app: Path) -> Path:
    return app.parent / f".freedom-codex-{app.stem}"


def record_dir(app: Path) -> Path:
    return storage(app) / BUNDLE_KEY


@contextmanager
def storage_lock(app: Path):
    directory = storage(app)
    directory.mkdir(mode=0o700, exist_ok=True)
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError(f"Backup directory must be a real directory: {directory}")
    descriptor = os.open(directory / "lock", os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW, 0o600)
    with os.fdopen(descriptor, "r+b") as lock:
        fcntl.flock(lock.fileno(), fcntl.LOCK_EX)
        yield


def read_receipt(app: Path) -> tuple[Path, str]:
    record = record_dir(app)
    receipt = record / "receipt.json"
    backup = record / "ChatGPT.app"
    if storage(app).is_symlink() or record.is_symlink() or receipt.is_symlink():
        raise ValueError("Unexpected symlink in the backup record.")
    require_target(backup)
    data = json.loads(receipt.read_text(encoding="utf-8"))
    digest = data.get("patched_sha256")
    if (
        data.get("build") != BUNDLE_KEY
        or data.get("stock_sha256") != STOCK_SHA256
        or not isinstance(digest, str)
        or len(digest) != 64
        or any(char not in "0123456789abcdef" for char in digest)
        or digest == STOCK_SHA256
    ):
        raise ValueError("Invalid backup receipt.")
    return backup, digest


def prepare_record(app: Path) -> tuple[Path, str]:
    target = record_dir(app)
    with tempfile.TemporaryDirectory(prefix="freedom-codex-build-", dir="/private/tmp") as build_dir:
        staged, patched_digest, changed = build_bundle(app, Path(build_dir))
        with tempfile.TemporaryDirectory(prefix=".prepare-", dir=storage(app)) as holding:
            prepared = Path(holding) / BUNDLE_KEY
            prepared.mkdir(mode=0o700)
            copy_bundle(staged, prepared / "ChatGPT.app")
            with (prepared / "receipt.json").open("x", encoding="utf-8") as stream:
                json.dump(
                    {"build": BUNDLE_KEY, "stock_sha256": STOCK_SHA256, "patched_sha256": patched_digest},
                    stream,
                    indent=2,
                )
                stream.write("\n")
                stream.flush()
                os.fsync(stream.fileno())
            rename_atomically(prepared, target, RENAME_EXCL)
    print(f"Prepared {changed} JavaScript resource changes.")
    return read_receipt(app)


def status(app: Path) -> None:
    version, build, identifier = decode_app(app)
    print(f"{identifier} {version} (build {build})")
    if (version, build, identifier) != (VERSION, BUILD, BUNDLE_ID):
        print("Unsupported version.")
        return
    digest = fingerprint(app / ARCHIVE)
    if digest == STOCK_SHA256:
        verify_bundle(app, original=True)
        print("Supported signed original.")
    elif record_dir(app).exists():
        backup, expected = read_receipt(app)
        if digest != expected or fingerprint(backup / ARCHIVE) != STOCK_SHA256:
            raise ValueError("Installed App or recovery copy differs from its receipt.")
        verify_bundle(app, original=False)
        verify_bundle(backup, original=True)
        print(f"Freedom Codex patch installed. Original App: {backup}")
    elif digest == PREVIOUS_REPAIR_SHA256:
        print("Recognized earlier repair. Restore its original App before installing this version.")
    else:
        print("Unrecognized archive fingerprint. No installation is supported on this copy.")
    print(f"ASAR SHA-256: {digest}")


def prepare(app: Path, output: Path) -> None:
    if output.suffix != ".app" or output.exists() or output.is_symlink():
        raise ValueError("Choose a new output path ending in .app.")
    parent = output.parent.resolve(strict=True)
    if parent.is_relative_to(app):
        raise ValueError("Output must be outside the source App.")
    with tempfile.TemporaryDirectory(prefix="freedom-codex-build-", dir="/private/tmp") as directory:
        staged, digest, changed = build_bundle(app, Path(directory))
        with tempfile.TemporaryDirectory(prefix=".freedom-codex-output-", dir=parent) as holding:
            finished = Path(holding) / output.name
            copy_bundle(staged, finished)
            verify_bundle(finished, original=False)
            rename_atomically(finished, parent / output.name, RENAME_EXCL)
    print(f"Prepared {changed} JavaScript resource changes at {parent / output.name}.")
    print(f"ASAR SHA-256: {digest}")


def activate(app: Path, alternate: Path, current_sha: str, alternate_sha: str) -> None:
    require_target(app)
    require_target(alternate)
    require_stopped(app)
    require_stopped(alternate)
    for path, expected in ((app, current_sha), (alternate, alternate_sha)):
        if fingerprint(path / ARCHIVE) != expected:
            raise ValueError("App or recovery copy changed after preparation.")
        verify_bundle(path, original=expected == STOCK_SHA256)
    native_tools = "Contents/Resources/cua_node"
    subprocess.run(["/usr/bin/diff", "-qr", app / native_tools, alternate / native_tools], check=True)
    require_stopped(app)
    require_stopped(alternate)
    rename_atomically(app, alternate, RENAME_SWAP)
    try:
        verify_bundle(app, original=alternate_sha == STOCK_SHA256)
    except BaseException:
        try:
            rename_atomically(app, alternate, RENAME_SWAP)
        except OSError as error:
            raise RuntimeError(f"Bundle swap could not be undone; check the backup at {alternate}") from error
        raise


def install(app: Path) -> None:
    require_target(app)
    with storage_lock(app):
        current = fingerprint(app / ARCHIVE)
        if current != STOCK_SHA256:
            if record_dir(app).exists():
                _, digest = read_receipt(app)
                if current == digest:
                    status(app)
                    return
            raise ValueError("Install requires the supported, signed original. Run status to inspect this App.")
        require_stopped(app)
        if record_dir(app).exists():
            backup, digest = read_receipt(app)
        else:
            backup, digest = prepare_record(app)
        activate(app, backup, STOCK_SHA256, digest)
        print(f"Installed the patch. Open {app} as usual.")
        print(f"Original App backup: {backup}")


def restore(app: Path) -> None:
    require_target(app)
    with storage_lock(app):
        if fingerprint(app / ARCHIVE) == STOCK_SHA256:
            verify_bundle(app, original=True)
            print("The original App is already active.")
            return
        backup, digest = read_receipt(app)
        activate(app, backup, digest, STOCK_SHA256)
        print(f"Restored the signed original. Open {app} as usual.")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", action="version", version=__version__)
    parser.add_argument("--app", type=Path, default=DEFAULT_APP, help="App bundle to inspect or patch")
    subcommands = parser.add_subparsers(dest="command", required=True)
    subcommands.add_parser("status", help="Inspect the installed build without modifying it")
    prepare_command = subcommands.add_parser("prepare", help="Generate a verified copy at a new path")
    prepare_command.add_argument("--output", type=Path, required=True)
    subcommands.add_parser("install", help="Install the patch and preserve the original bundle")
    subcommands.add_parser("restore", help="Atomically restore the signed original bundle")
    args = parser.parse_args()
    try:
        require_platform()
        app = args.app.expanduser()
        if app.is_symlink():
            raise ValueError("The selected App must not be a symbolic link.")
        app = app.resolve(strict=True)
        if args.command == "prepare":
            prepare(app, args.output.expanduser().absolute())
        elif args.command == "status":
            status(app)
        elif args.command == "install":
            install(app)
        else:
            restore(app)
    except (OSError, RuntimeError, ValueError, subprocess.CalledProcessError) as error:
        print(f"freedom-codex: {error}", file=sys.stderr)
        return 1
    return 0

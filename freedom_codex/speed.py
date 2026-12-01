"""Keep the native Fast controls available for API providers on the supported build."""

from __future__ import annotations

import re

from .asar import Archive


# Rspack repeats the same functions in several lazy route bundles.
ACCESS_CHUNKS = frozenset({209295, 209592, 25051, 268134, 274339, 29761,
                           510437, 563265, 634554, 662827, 887074, 904989})
REQUEST_CHUNKS = frozenset({204276, 208595, 306174, 325898, 36446, 731023, 837808})
HOST_CHUNK = 49792
MAIN_HOST = ".vite/build/app-server-host.js"
CHUNK_PATH = re.compile(r"webview/assets/async/(\d+)\.[0-9a-f]+\.js")

# The native access hook still queries configRequirements and honors its result.
ACCESS = re.compile(
    rb'(?P<account>\w+)\?\.authMethod==="chatgpt"\|\|'
    rb'(?P=account)\?\.authMethod==="personalAccessToken"\|\|'
    rb'(?P=account)\?\.authMethod==="amazonBedrock"(?=,\w+=(?P=account)\?\.authMethod\?\?null)'
)
REQUEST = re.compile(
    rb'if\("chatgpt"!==(\w+)&&"personalAccessToken"!==\1&&"amazonBedrock"!==\1'
    rb'\)(?=return null;let \w=await \(0,\w\.Wr\)\(e,t,\{priority:"critical"\}\))'
)
# Keep the existing Copilot exclusion before the saved tier resolver's account check.
HOST = re.compile(
    rb'(?<=await t\.isUsingCopilotInference\(\)\)return!1;)'
    rb'let (\w+)=await e\.getAccount\(\{priority:"critical"\}\);'
    rb'return \1\.account\?\.type==="chatgpt"\|\|\1\.account\?\.type==="amazonBedrock"'
    rb'(?=\},e\.getThreadModelProvider\()'
)


def allow_provider(match: re.Match[bytes]) -> bytes:
    account = match.group("account")
    return (
        match[0] + b'||' + account + b'?.authMethod==="apikey"'
        b'||(' + account + b'?.authMethod==null&&' + account + b'?.requiresAuth===false)'
    )


def allow_request(match: re.Match[bytes]) -> bytes:
    method = match[1]
    return match[0][:-1] + b'&&"apikey"!==' + method + b'&&!(' + method + b'==null&&t==="local"))'


def allow_saved_tier(match: re.Match[bytes]) -> bytes:
    account = match[1]
    return (
        match[0] + b'||' + account + b'.account?.type==="apiKey"'
        b'||(e.getHostId()==="local"&&' + account + b'.requiresOpenaiAuth===false)'
    )


def speed_replacements(archive: Archive) -> dict[str, bytes]:
    bundled = {}
    for path in archive.paths():
        match = CHUNK_PATH.fullmatch(path)
        if match:
            chunk = int(match[1])
            if chunk in ACCESS_CHUNKS | REQUEST_CHUNKS | {HOST_CHUNK}:
                if chunk in bundled:
                    raise ValueError(f"Ambiguous renderer chunk {chunk}")
                bundled[chunk] = path
    if bundled.keys() != ACCESS_CHUNKS | REQUEST_CHUNKS | {HOST_CHUNK}:
        raise ValueError("Expected Fast resources are missing.")

    replacements = {}
    rules = (
        (ACCESS, allow_provider, [bundled[chunk] for chunk in sorted(ACCESS_CHUNKS)]),
        (REQUEST, allow_request, [bundled[chunk] for chunk in sorted(REQUEST_CHUNKS)]),
        (HOST, allow_saved_tier, [bundled[HOST_CHUNK], MAIN_HOST]),
    )
    for pattern, edit, paths in rules:
        for path in paths:
            resource, matched = pattern.subn(edit, archive.read(path))
            if matched != 1:
                raise ValueError(f"Expected one Fast rule match in {path}, found {matched}")
            replacements[path] = resource
    return replacements

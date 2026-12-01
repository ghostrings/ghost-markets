#!/usr/bin/env python3
"""Verify the public snapshot and original source provenance, read-only."""
from pathlib import Path, PurePosixPath
import hashlib, json, re, sys, zipfile
ROOT = Path(__file__).resolve().parents[1]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def checked_file(root, name):
    p = PurePosixPath(name)
    if not p.parts or p.is_absolute() or '..' in p.parts or '\\' in name or p.as_posix() != name:
        raise ValueError('Unsafe manifest path')
    f = root / p
    if not f.is_file() or f.is_symlink() or f.resolve() != f or not f.resolve().is_relative_to(root):
        raise ValueError('Missing or nonregular source: ' + name)
    return f

def verify(root=ROOT):
    root = root.resolve(strict=True)
    expected = {}
    for line in (root/'SHA256SUMS').read_text(encoding='utf-8').splitlines():
        match = re.fullmatch(r'([a-f0-9]{64})  (.+)', line)
        if not match:
            raise ValueError('Malformed manifest')
        digest, name = match.groups()
        if name in expected or name == 'SHA256SUMS':
            raise ValueError('Duplicate or self-referential manifest entry')
        expected[name] = digest
        if sha(checked_file(root, name)) != digest:
            raise ValueError('Hash mismatch: ' + name)
    if not expected:
        raise ValueError('Empty manifest')
    # Refuse unexpected source files in the exact snapshot directories. Ignore
    # Git metadata and developer-generated caches/build outputs.
    skip = {'.git', '__pycache__', 'target', 'node_modules'}
    actual = set()
    for f in root.rglob('*'):
        name = f.relative_to(root).as_posix()
        if set(PurePosixPath(name).parts) & skip:
            continue
        if f.is_symlink():
            raise ValueError('Unexpected symlink: ' + name)
        if f.is_file() and name not in {'SHA256SUMS', '.DS_Store'}:
            actual.add(name)
    if actual != set(expected):
        raise ValueError('Snapshot file set mismatch (missing %d; extra %d)' % (len(set(expected)-actual), len(actual-set(expected))))
    origins = json.loads((root/'provenance/source-origins.json').read_text())
    preserved = 0
    for p in origins['packages']:
        for name,digest in p['preserved_files'].items():
            dest = p['repository_directory']+'/'+name
            if expected.get(dest) != digest:
                raise ValueError('Original source identity mismatch: '+dest)
            preserved += 1
    archive = checked_file(root,'reproduction/market-identity-genesis.zip')
    source = next(p for p in origins['packages'] if p['archive']=='market-identity-genesis.zip')
    if sha(archive) != source['original_sha256']:
        raise ValueError('Historical reproduction archive identity mismatch')
    with zipfile.ZipFile(archive) as z:
        if z.testzip() is not None:
            raise ValueError('Reproduction archive CRC failed')
    return len(expected), preserved

if __name__ == '__main__':
    try:
        n,p = verify()
    except (OSError,ValueError,KeyError) as e:
        sys.exit('INTEGRITY FAILED: '+str(e))
    print(f'INTEGRITY PASSED: {n} snapshot files; {p} original source identities. Not a build or audit.')

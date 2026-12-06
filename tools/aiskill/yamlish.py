#!/usr/bin/env python3
"""Minimal YAML subset loader.

Handles exactly what the manifests and COS.md task blocks use:
  - comments on their own line
  - `key: scalar`
  - `key:` followed by an indented block
  - `  - item` sequences
  - `key: [a, b]` inline sequences
  - one or two levels of nested mapping
  - quoted scalars

Falls back to PyYAML when it is installed, so user-edited files with richer
syntax still parse. Stdlib-only otherwise, so the CLI runs anywhere.
"""
import re

def _strip_comment(line):
    s = line.lstrip()
    if s.startswith("#"):
        return ""
    return line.rstrip()

def _unquote(v):
    v = v.strip()
    if len(v) >= 2 and v[0] == v[-1] and v[0] in ("'", '"'):
        return v[1:-1]
    return v

def _scalar(v):
    v = _unquote(v)
    low = v.lower()
    if low in ("true", "false"):
        return low == "true"
    if low in ("null", "~", ""):
        return None
    if re.fullmatch(r"-?\d+", v):
        return int(v)
    if re.fullmatch(r"-?\d+\.\d+", v):
        return float(v)
    return v

def _inline_list(v):
    inner = v.strip()[1:-1].strip()
    if not inner:
        return []
    out, buf, q = [], "", None
    for ch in inner:
        if q:
            buf += ch
            if ch == q:
                q = None
        elif ch in "'\"":
            q = ch
            buf += ch
        elif ch == ",":
            out.append(_scalar(buf)); buf = ""
        else:
            buf += ch
    if buf.strip():
        out.append(_scalar(buf))
    return out

def _parse_block(lines, i, indent):
    """Parse a block at the given indent. Returns (value, next_index)."""
    # sequence?
    if i < len(lines) and lines[i][1].lstrip().startswith("- "):
        items = []
        while i < len(lines):
            ind, txt = lines[i]
            if ind < indent or not txt.lstrip().startswith("- "):
                break
            if ind > indent:
                break
            items.append(_scalar(txt.lstrip()[2:]))
            i += 1
        return items, i

    result = {}
    while i < len(lines):
        ind, txt = lines[i]
        if ind < indent:
            break
        if ind > indent:
            i += 1
            continue
        body = txt.strip()
        if not body:
            i += 1
            continue
        if ":" not in body:
            i += 1
            continue
        key, _, rest = body.partition(":")
        key = _unquote(key.strip())
        rest = rest.strip()
        i += 1
        if rest == "":
            # nested block or empty
            if i < len(lines) and lines[i][0] > ind:
                val, i = _parse_block(lines, i, lines[i][0])
                result[key] = val
            else:
                result[key] = None
        elif rest.startswith("[") and rest.endswith("]"):
            result[key] = _inline_list(rest)
        else:
            result[key] = _scalar(rest)
    return result, i

def loads(text):
    """Parse YAML text into Python objects."""
    try:
        import yaml  # type: ignore
        return yaml.safe_load(text)
    except Exception:
        pass

    raw = [_strip_comment(l) for l in text.splitlines()]
    lines = []
    for l in raw:
        if not l.strip():
            continue
        indent = len(l) - len(l.lstrip(" "))
        lines.append((indent, l))
    if not lines:
        return None
    value, _ = _parse_block(lines, 0, lines[0][0])
    return value

def load_file(path):
    with open(path, encoding="utf-8") as f:
        return loads(f.read())

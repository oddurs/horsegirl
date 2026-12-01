"""Prototype importers for SPIKE-89: Docker Compose and Cargo workspaces.

Each importer prints a horsegirl file on standard output, and a JSON line of
counts on standard error. Every link cites the line that names its far end,
as a path relative to the root, so `horsegirl verify --root ROOT` can hold it.

    python3 -I imp.py compose ROOT FILE
    python3 -I imp.py cargo ROOT
    python3 -I imp.py yaml FILE      # the subset reader's parse, as JSON
"""

import json
import os
import re
import subprocess
import sys

# A name or value that holds one of these must be quoted (the language card).
SPECIAL = re.compile(r"[,:{}@]|->|^\s|\s$|^#|\?$|^\"")


def q(text):
    if SPECIAL.search(text) or text == "":
        return '"' + text.replace('"', "'") + '"'
    return text


# The subset of YAML that compose files use: block mappings and sequences by
# indentation, one-line flow sequences and mappings, quoted scalars, comments,
# and block scalars (| and >), whose text is skipped. Anything else (anchors,
# merges, tags, a flow that spans lines) is counted as not understood.


class Node:
    def __init__(self, value, line):
        self.value = value  # dict of key -> Node, list of Node, or str
        self.line = line


def unquote(s):
    s = s.strip()
    if len(s) >= 2 and s[0] == s[-1] and s[0] in "\"'":
        return s[1:-1]
    return s


def strip_comment(s):
    out, quote = [], None
    for i, c in enumerate(s):
        if quote:
            if c == quote:
                quote = None
        elif c in "\"'":
            quote = c
        elif c == "#" and (i == 0 or s[i - 1] in " \t"):
            break
        out.append(c)
    return "".join(out).rstrip()


def split_flow(s):
    parts, depth, quote, cur = [], 0, None, ""
    for c in s:
        if quote:
            cur += c
            if c == quote:
                quote = None
            continue
        if c in "\"'":
            quote = c
        elif c in "[{":
            depth += 1
        elif c in "]}":
            depth -= 1
        elif c == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
            continue
        cur += c
    if cur.strip():
        parts.append(cur.strip())
    return parts


def key_split(s):
    """`key: rest` -> (key, rest), or None when s is not a mapping entry."""
    m = re.match(r'^("[^"]*"|\'[^\']*\'|[^\s:"\'\[{][^:]*?)\s*:(\s+(.*))?$', s)
    if not m:
        return None
    return unquote(m.group(1)), (m.group(3) or "")


class Reader:
    def __init__(self, text):
        self.lines = []
        for n, raw in enumerate(text.split("\n"), 1):
            body = strip_comment(raw)
            if body.strip() == "" or body.strip() == "---":
                continue
            indent = len(body) - len(body.lstrip(" "))
            self.lines.append((n, indent, body.strip()))
        self.i = 0
        self.unknown = []

    def scalar(self, s, line):
        s = s.strip()
        if s.startswith("[") and s.endswith("]"):
            return Node([self.scalar(p, line) for p in split_flow(s[1:-1])], line)
        if s.startswith("{") and s.endswith("}"):
            d = {}
            for p in split_flow(s[1:-1]):
                kv = key_split(p)
                if kv:
                    d[kv[0]] = self.scalar(kv[1], line)
                else:
                    d[unquote(p)] = Node("", line)
            return Node(d, line)
        if s[:1] in "&*!" or s.startswith("<<") or (s[:1] in "[{"):
            self.unknown.append(line)
        return Node(unquote(s), line)

    def skip_block_scalar(self, indent):
        while self.i < len(self.lines) and self.lines[self.i][1] > indent:
            self.i += 1

    def value_after(self, rest, line, indent):
        if rest in ("|", ">", "|-", ">-", "|+", ">+"):
            self.skip_block_scalar(indent)
            return Node("", line)
        if rest == "":
            if self.i < len(self.lines) and (
                self.lines[self.i][1] > indent
                or (self.lines[self.i][1] == indent and self.lines[self.i][2].startswith("- "))
            ):
                return self.block(self.lines[self.i][1])
            return Node("", line)
        return self.scalar(rest, line)

    def block(self, indent):
        n, ind, s = self.lines[self.i]
        if s == "-" or s.startswith("- "):
            items = []
            while self.i < len(self.lines):
                n, ind, s = self.lines[self.i]
                if ind != indent or not (s == "-" or s.startswith("- ")):
                    break
                self.i += 1
                rest = s[1:].strip()
                kv = key_split(rest) if rest else None
                if kv and not rest.startswith(("'", '"')):
                    # A mapping that starts on the dash line.
                    inner = indent + 2
                    d = {kv[0]: self.value_after(kv[1], n, inner)}
                    if self.i < len(self.lines) and self.lines[self.i][1] > indent:
                        more = self.block(self.lines[self.i][1])
                        if isinstance(more.value, dict):
                            d.update(more.value)
                    items.append(Node(d, n))
                else:
                    items.append(self.value_after(rest, n, indent))
            return Node(items, self.lines[self.i - 1][0])
        d, first = {}, n
        while self.i < len(self.lines):
            n, ind, s = self.lines[self.i]
            if ind < indent:
                break
            if ind > indent:
                self.unknown.append(n)
                self.i += 1
                continue
            kv = key_split(s)
            self.i += 1
            if not kv:
                self.unknown.append(n)
                continue
            if kv[0] == "<<":
                self.unknown.append(n)
            node = self.value_after(kv[1], n, indent)
            node.key_line = n
            d[kv[0]] = node
        return Node(d, first)

    def read(self):
        if not self.lines:
            return Node({}, 1)
        return self.block(self.lines[0][1])


def plain(node):
    v = node.value
    if isinstance(v, dict):
        return {k: plain(x) for k, x in v.items()}
    if isinstance(v, list):
        return [plain(x) for x in v]
    return v


def compose(root, path):
    rel = os.path.relpath(path, root)
    reader = Reader(open(path, encoding="utf-8").read())
    doc = reader.read()
    services = doc.value.get("services") if isinstance(doc.value, dict) else None
    services = services.value if services and isinstance(services.value, dict) else {}
    names = list(services)
    out = [f"# Imported from {rel}. Each link cites the line that names its far end."]
    counts = {"things": len(names), "links": 0, "guesses": 0, "inferred": 0, "facts": 0, "unknown": len(reader.unknown)}
    links = {}  # (from, to) -> (line, label, guess)

    def add(a, b, line, label="", guess=False):
        if b not in services or a == b:
            return
        if guess:
            counts["inferred"] += 1
        old = links.get((a, b))
        if old is None or (old[2] and not guess):
            links[(a, b)] = (line, label, guess)

    for name, svc in services.items():
        if not isinstance(svc.value, dict):
            continue
        v = svc.value
        for key in ("depends_on", "links"):
            dep = v.get(key)
            if dep is None:
                continue
            if isinstance(dep.value, list):
                for item in dep.value:
                    if isinstance(item.value, str):
                        add(name, item.value.split(":")[0], item.line)
            elif isinstance(dep.value, dict):
                for target, node in dep.value.items():
                    add(name, target, getattr(node, "key_line", node.line))
        mode = v.get("network_mode")
        if mode and isinstance(mode.value, str) and mode.value.startswith("service:"):
            add(name, mode.value[8:], mode.line)
        env = v.get("environment")
        pairs = []
        if env and isinstance(env.value, dict):
            pairs = [(k, n.value, n.line) for k, n in env.value.items() if isinstance(n.value, str)]
        elif env and isinstance(env.value, list):
            pairs = [(i.value.split("=")[0], i.value.partition("=")[2], i.line) for i in env.value if isinstance(i.value, str)]
        for key, value, line in pairs:
            for other in names:
                # A host name in a URL or host:port, as in postgres://u@db:5432 or http://api:8080.
                if other != name and re.search(r"(^|[/@])" + re.escape(other) + r"(:\d+|/|$)", value):
                    add(name, other, line, key, guess=True)
    for name, svc in services.items():
        v = svc.value if isinstance(svc.value, dict) else {}
        image = v.get("image")
        build = v.get("build")
        if image and isinstance(image.value, str):
            out.append(f"{q(name)} {{ image: {q(image.value)} }} @ {rel}:{image.line}")
            counts["facts"] += 1
        elif build is not None:
            ctx = build.value if isinstance(build.value, str) else plain(build).get("context", ".") if isinstance(build.value, dict) else "."
            line = build.line if isinstance(build.value, str) else getattr(build, "key_line", build.line)
            out.append(f"{q(name)} {{ build: {q(ctx)} }} @ {rel}:{line}")
            counts["facts"] += 1
        else:
            out.append(q(name))
    for (a, b), (line, label, guess) in links.items():
        text = f"{q(a)} -> {q(b)}"
        if label:
            text += f": {q(label)}"
        if guess:
            text += " ?"
            counts["guesses"] += 1
        counts["links"] += 1
        out.append(f"{text} @ {rel}:{line}")
    return "\n".join(out) + "\n", counts


def cargo(root):
    meta = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
            cwd=root, capture_output=True, text=True, check=True,
        ).stdout
    )
    members = {p["name"]: p for p in meta["packages"]}
    out = ["# Imported from the Cargo workspace. Each link cites the line that declares the dependency."]
    counts = {"things": len(members), "links": 0, "guesses": 0, "facts": 0, "external": 0, "uncited": 0}
    seen = set()
    for name in sorted(members):
        p = members[name]
        manifest = p["manifest_path"]
        rel = os.path.relpath(manifest, os.path.realpath(root))
        lines = open(manifest, encoding="utf-8").read().split("\n")
        for dep in p["dependencies"]:
            if dep["name"] not in members or not dep.get("path"):
                counts["external"] += 1
                continue
            key = dep.get("rename") or dep["name"]
            kind = dep["kind"]
            section = {None: "dependencies", "dev": "dev-dependencies", "build": "build-dependencies"}[kind]
            line, current = None, None
            for n, text in enumerate(lines, 1):
                h = re.match(r"^\s*\[(.+)\]\s*$", text)
                if h:
                    current = h.group(1).strip()
                    # [dependencies.key], or [target.'cfg(...)'.dependencies.key]
                    if (current == f"{section}.{key}" or current.endswith(f".{section}.{key}")) and line is None:
                        line = n
                    continue
                if current and (current == section or current.endswith("." + section)) and re.match(r'^\s*"?' + re.escape(key) + r'"?\s*(=|\.)', text):
                    line = line or n
            label = "" if kind is None else kind
            if (name, dep["name"], label) in seen:
                continue
            seen.add((name, dep["name"], label))
            text = f"{q(name)} -> {q(dep['name'])}" + (f": {label}" if label else "")
            if line is None:
                counts["uncited"] += 1
                out.append(text)
            else:
                out.append(f"{text} @ {rel}:{line}")
            counts["links"] += 1
    linked = {l.split(" -> ")[0] for l in out[1:]} | {l.split(" -> ")[1].split(":")[0].split(" @")[0] for l in out[1:]}
    for name in sorted(members):
        if q(name) not in linked:
            out.append(q(name))
    return "\n".join(out) + "\n", counts


def main():
    kind = sys.argv[1]
    if kind == "yaml":
        r = Reader(open(sys.argv[2], encoding="utf-8").read())
        print(json.dumps(plain(r.read()), sort_keys=True))
        print(json.dumps({"unknown": r.unknown}), file=sys.stderr)
        return
    if kind == "compose":
        text, counts = compose(sys.argv[2], sys.argv[3])
    else:
        text, counts = cargo(sys.argv[2])
    sys.stdout.write(text)
    print(json.dumps(counts), file=sys.stderr)


main()

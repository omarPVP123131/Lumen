#!/usr/bin/env python3
"""Reconocedor EBNF independiente y acotado; no invoca el parser de LÚMEN.

No prueba equivalencia universal ni interpreta semántica. Reconoce sólo el
subconjunto y léxico documentados en README.md, con consumo completo de entrada.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
BUILTINS = {"IDENT", "INT", "FLOAT", "STRING", "TYPE_CLOSE", "TYPE_SUFFIX"}
# Contextual receiver spellings and underscore are identifiers in the Rust lexer.
CONTEXTUAL_IDENTIFIERS = {"este", "self", "yo", "_"}


class Grammar:
    def __init__(self, text):
        text = re.sub(r"\(\*.*?\*\)", "", text, flags=re.S)
        self.tokens = re.findall(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[=;|,{}\[\]()]', text)
        remainder = re.sub(r'"(?:\\.|[^"\\])*"|[A-Za-z_]\w*|[=;|,{}\[\]()]|\s+', "", text)
        if remainder:
            raise ValueError("Unsupported EBNF text: " + remainder)
        self.pos = 0
        self.rules = {}
        while self.pos < len(self.tokens):
            name = self.take()
            self.expect("=")
            if name in self.rules:
                raise ValueError("Duplicate rule: " + name)
            self.rules[name] = self.alternative()
            self.expect(";")
        self.literals = set()
        self.references = set()
        for node in self.rules.values():
            self.collect(node)
        missing = self.references - set(self.rules) - BUILTINS
        if missing:
            raise ValueError("Undefined rules: " + repr(sorted(missing)))

    def take(self):
        if self.pos >= len(self.tokens):
            raise ValueError("Unexpected end of grammar")
        result = self.tokens[self.pos]
        self.pos += 1
        return result

    def expect(self, token):
        if self.take() != token:
            raise ValueError("Expected " + token)

    def peek(self):
        return self.tokens[self.pos] if self.pos < len(self.tokens) else None

    def alternative(self):
        nodes = [self.sequence()]
        while self.peek() == "|":
            self.take()
            nodes.append(self.sequence())
        return ("alt", nodes)

    def sequence(self):
        nodes = [self.atom()]
        while self.peek() == ",":
            self.take()
            nodes.append(self.atom())
        return ("seq", nodes)

    def atom(self):
        t = self.take()
        if t in ("(", "[", "{"):
            node = self.alternative()
            self.expect({"(": ")", "[": "]", "{": "}"}[t])
            return ({"(": "group", "[": "opt", "{": "rep"}[t], node)
        if t.startswith('"'):
            return ("lit", json.loads(t))
        if re.fullmatch(r"[A-Za-z_]\w*", t):
            return ("ref", t)
        raise ValueError("Unexpected grammar token: " + t)

    def collect(self, node):
        kind, value = node
        if kind == "lit":
            self.literals.add(value)
        elif kind == "ref":
            self.references.add(value)
        elif kind in ("seq", "alt"):
            for child in value:
                self.collect(child)
        else:
            self.collect(value)

    def tokenize(self, source):
        # Deliberately limited lexical contract: decimal literals, quoted strings,
        # identifiers, line comments and punctuation used by the scoped grammar.
        literals = self.literals | ({">", ">>"} if "TYPE_CLOSE" in self.references else set())
        if "TYPE_SUFFIX" in self.references:
            # Rust keeps ?: and ?. atomic; neither is a type suffix.
            literals |= {"?", "?:", "?."}
        punctuation = sorted((x for x in literals if not re.fullmatch(r"[A-Za-z_]\w*", x)), key=lambda x: (-len(x), x))
        pattern = re.compile(
            r'(?P<SPACE>\s+)|(?P<COMMENT>//[^\n]*)|'
            r'(?P<STRING>"(?:\\.|[^"\\])*")|(?P<FLOAT>\d+\.\d+)|'
            r'(?P<INT>\d+)|(?P<IDENT>[A-Za-z_]\w*)|(?P<PUNCT>'
            + ("|".join(re.escape(x) for x in punctuation) or r"(?!)") + r')'
        )
        tokens = []
        pos = 0
        while pos < len(source):
            match = pattern.match(source, pos)
            if not match:
                raise ValueError("Character outside scoped lexer at offset " + str(pos))
            kind, text = match.lastgroup, match.group()
            if kind not in ("SPACE", "COMMENT"):
                if kind == "IDENT" and text in self.literals and text not in CONTEXTUAL_IDENTIFIERS:
                    kind = "KEYWORD"
                tokens.append((kind, text))
            pos = match.end()
        return tokens

    def accepts(self, source, start="program"):
        tokens = self.tokenize(source)
        memo, active = {}, set()

        def rule(name, pos):
            key = (name, pos)
            if key in memo:
                return memo[key]
            if key in active:
                raise ValueError("Left recursion in grammar: " + name)
            active.add(key)
            result = match(self.rules[name], pos)
            active.remove(key)
            memo[key] = result
            return result

        def match(node, pos):
            kind, value = node
            # Even positions are token boundaries; odd positions are the
            # second half of >>, reachable/consumable only by TYPE_CLOSE.
            # The cursor (including parity) is part of every memoization key:
            # alternatives never share a mutable pending-token flag.
            index, half = divmod(pos, 2)
            if kind == "lit":
                return {pos + 2} if not half and index < len(tokens) and tokens[index][1] == value else set()
            if kind == "ref":
                if value == "TYPE_SUFFIX":
                    # parse_type consumes all consecutive Question tokens.
                    # Unlike EBNF repetition this result cannot backtrack to
                    # donate a ? to an ungrouped cast's ternary expression.
                    # At half a >>, only empty consumption is possible; the
                    # pending half remains exclusively for TYPE_CLOSE.
                    if half:
                        return {pos}
                    end = index
                    while end < len(tokens) and tokens[end][1] == "?":
                        end += 1
                    return {2 * end}
                if value == "TYPE_CLOSE":
                    if index >= len(tokens):
                        return set()
                    if tokens[index][1] == ">>":
                        return {pos + 1}
                    return {pos + 2} if not half and tokens[index][1] == ">" else set()
                if value in BUILTINS:
                    return {pos + 2} if not half and index < len(tokens) and tokens[index][0] == value else set()
                return rule(value, pos)
            if kind == "group":
                return match(value, pos)
            if kind == "alt":
                return set().union(*(match(child, pos) for child in value))
            if kind == "seq":
                positions = {pos}
                for child in value:
                    positions = set().union(*(match(child, p) for p in positions))
                    if not positions:
                        break
                return positions
            if kind == "opt":
                return {pos} | match(value, pos)
            if kind == "rep":
                seen, pending = {pos}, {pos}
                while pending:
                    following = set().union(*(match(value, p) for p in pending)) - seen
                    seen |= following
                    pending = following
                return seen
            raise ValueError("Unknown node " + kind)

        return 2 * len(tokens) in rule(start, 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    path = ROOT / "docs/spec/gramatica-base-verificada.ebnf"
    corpus = ROOT / "tests/gramatica/corpus.json"
    grammar = Grammar(path.read_text())
    results = []
    for case in json.loads(corpus.read_text())["cases"]:
        if case["scope"] != "subset":
            continue
        source = ROOT / "tests/gramatica" / case["file"]
        error = None
        try:
            accepted = grammar.accepts(source.read_text())
        except ValueError as exc:
            accepted, error = False, str(exc)
        # These fixtures must stay inside the scoped lexical contract, even
        # for syntactic rejection. Do not treat recognizer bugs as valid rejects.
        ok = error is None and accepted == case["accept"]
        results.append(dict(id=case["id"], accepted=accepted, expected=case["accept"], error=error, status="PASS" if ok else "FAIL"))
        print(results[-1]["status"], case["id"])
    report = dict(scope="Finite scoped EBNF corpus, not full language equivalence", grammar_sha256=hashlib.sha256(path.read_bytes()).hexdigest(), corpus_sha256=hashlib.sha256(corpus.read_bytes()).hexdigest(), results=results, counts={x: sum(r["status"] == x for r in results) for x in ["PASS", "FAIL"]})
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(report["counts"])
    return int(bool(report["counts"]["FAIL"]))


if __name__ == "__main__":
    raise SystemExit(main())

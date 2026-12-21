"""The boundary between the engine library (mtg-kernel/src/lib.rs) and the training library (lib_train.rs).

Each training module is declared in both crate roots: under `#[cfg(test)]` in lib.rs, so its unit tests stay in
the engine's lib-test, and under `#[cfg(not(test))]` in lib_train.rs, the library of the mtg-kernel-train package
that the training bins link. A training module declared in lib_train.rs alone would have its unit tests silently
never compiled; a module or source file compiled by both libraries outside tests would be two copies of its code
and statics. The module names are read from the two roots, never listed here, except the engine's test-only
modules below.
"""
import os
import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SRC = ROOT / "mtg-kernel" / "src"
ENGINE_ROOT = SRC / "lib.rs"
TEST = "#[cfg(test)]"
NOT_TEST = "#[cfg(not(test))]"
# The modules lib.rs declares under #[cfg(test)] that no non-test code uses: test support and test-only
# harnesses. A new #[cfg(test)] module of lib.rs goes here when only tests use it; a training module is declared
# in lib_train.rs as well.
TEST_ONLY = {
    "current_actor_probe_v1",
    "kernel_native_search_calibration_runner_v1",
    "multirun_launch_ticket_v1",
    "native_forward_determinism_probe_v1",
    "native_gate3_terminal_blind_coefficient_screen_v1",
    "native_population_runtime_resolution_v1",
    "native_test_support_local_evidence_v1",
    "store_v2_resume_walk_timing_harness_v1",
    "test_temp_dir_v1",
    "w128_cost_harness_v1",
}
DECLARATION = re.compile(r"^(?:pub(?:\([a-z ]+\))? )?mod ([a-z_][a-z0-9_]*);\s*$")


def training_root():
    manifest = tomllib.loads((ROOT / "mtg-kernel-train" / "Cargo.toml").read_text(encoding="utf-8"))
    return (ROOT / "mtg-kernel-train" / manifest["lib"]["path"]).resolve()


def declarations(text):
    """[(name, its attribute and doc-comment lines, its line)] for each `mod name;` item of a crate root."""
    found, attributes, pending = [], [], ""
    for line in text.splitlines():
        stripped = line.strip()
        if pending:
            pending += "\n" + line
            if pending.count("[") <= pending.count("]"):
                attributes.append(pending)
                pending = ""
            continue
        if stripped.startswith("#["):
            if stripped.count("[") > stripped.count("]"):
                pending = line
            else:
                attributes.append(line)
            continue
        if stripped.startswith("///"):
            attributes.append(line)
            continue
        if not stripped or stripped.startswith("//"):
            continue
        match = DECLARATION.match(line)
        if match:
            found.append((match.group(1), tuple(attributes), line))
        attributes = []
    return found


# ---------------------------------------------------------------------------------------------- module-tree walk
LEXEME = re.compile(r"""//[^\n]*|/\*(?:[^*]|\*(?!/))*\*/|b?r(\#*)".*?"\1|b?"(?:\\.|[^"\\])*"|'(?:\\.[^'\n]*|[^'\\\n])'""",
                    re.DOTALL)
CFG_TEST = re.compile(r"#\[cfg\(\s*(?:all\(\s*)?test\b")
MODULE = re.compile(r"\bmod\s+([a-z_][a-z0-9_]*)\s*;")
BRACE = re.compile(r"[{};]")
INCLUDE = re.compile(r'\binclude!\(\s*"([^"]+)"\s*\)')
PATH = re.compile(r'#\[path\s*=\s*"([^"]+)"\s*\]')


def blank(text):
    """The text with comments and the contents of string and char literals blanked, offsets kept."""
    def keep_lines(match):
        token = match.group(0)
        if token.startswith("/"):
            return re.sub(r"[^\n]", " ", token)
        quote = token.index(token[-1] if token[-1] == "'" else '"')
        return token[:quote + 1] + re.sub(r"[^\n]", " ", token[quote + 1:-1]) + token[-1]
    return LEXEME.sub(keep_lines, text)


def test_regions(code):
    """[(start, end)] of the items under a cfg(test) attribute (to the end of their block or `;`)."""
    regions = []
    for match in CFG_TEST.finditer(code):
        if regions and match.start() < regions[-1][1]:
            continue
        depth, end = 0, len(code)
        for brace in BRACE.finditer(code, code.find("]", match.end()) + 1):
            depth += {"{": 1, "}": -1, ";": 0}[brace.group(0)]
            if depth == 0 and brace.group(0) != "{":
                end = brace.end()
                break
        regions.append((match.start(), end))
    return regions


def non_test_children(path, child_directory, path_directory):
    """(file, child directory, #[path] directory) of each module file and include! a file reaches outside tests."""
    raw = path.read_text(encoding="utf-8", errors="replace")
    if "mod " not in raw and "include!" not in raw:
        return []
    code = blank(raw)
    regions = test_regions(code)
    in_test = lambda offset: any(start <= offset < end for start, end in regions)
    children = []
    for match in MODULE.finditer(code):
        prefix = code[max(0, match.start() - 400):match.start()]
        cut = max(prefix.rfind(";"), prefix.rfind("}"), prefix.rfind("{")) + 1
        attributes_code = prefix[cut:]
        attributes_raw = raw[max(0, match.start() - 400):match.start()][cut:]
        if in_test(match.start()) or CFG_TEST.search(attributes_code):
            continue
        explicit = PATH.search(attributes_raw)
        if explicit:
            # A file loaded through #[path] resolves its own modules like a mod.rs file.
            target = (path_directory / explicit.group(1)).resolve()
            children.append((target, target.parent, target.parent))
            continue
        name = match.group(1)
        for target, own in ((child_directory / f"{name}.rs", child_directory / name),
                            (child_directory / name / "mod.rs", child_directory / name)):
            if target.exists():
                children.append((target.resolve(), own, target.parent))
                break
    for match in INCLUDE.finditer(code):
        literal = raw[match.start(1):match.end(1)]
        if literal.endswith(".rs") and not in_test(match.start()):
            # Included text is part of the including file: its modules resolve as the includer's.
            children.append(((path.parent / literal).resolve(), child_directory, path_directory))
    return children


def walk(root):
    """The files a crate root reaches outside tests, through `mod`, `#[path]` and `include!`."""
    root = root.resolve()
    seen, stack = set(), [(root, root.parent, root.parent)]
    while stack:
        path, child_directory, path_directory = stack.pop()
        if path in seen or not path.is_file():
            continue
        seen.add(path)
        stack.extend(non_test_children(path, child_directory, path_directory))
    return seen


def is_test_declaration(attributes):
    """Whether a declaration is compiled only in test builds (cfg(test) or cfg(all(test, ...)))."""
    return any(CFG_TEST.match(a.strip()) for a in attributes)


class BoundaryTests(unittest.TestCase):
    def setUp(self):
        self.training_root = training_root()
        self.engine = declarations(ENGINE_ROOT.read_text(encoding="utf-8"))
        self.training = declarations(self.training_root.read_text(encoding="utf-8"))

    def test_the_training_root_is_beside_the_engine_root(self):
        self.assertEqual(self.training_root.parent, ENGINE_ROOT.resolve().parent)
        self.assertNotEqual(self.training_root, ENGINE_ROOT.resolve())

    def test_each_root_declares_a_module_once(self):
        for root, found in (("lib.rs", self.engine), ("training root", self.training)):
            names = [name for name, _, _ in found]
            with self.subTest(root=root):
                self.assertTrue(names)
                self.assertEqual(sorted({n for n in names if names.count(n) > 1}), [])

    def test_every_training_module_is_a_cfg_test_module_of_the_engine_with_the_same_attributes(self):
        engine = {name: (attributes, line) for name, attributes, line in self.engine}
        for name, attributes, line in self.training:
            with self.subTest(module=name):
                # cfg(not(test)) first, so lib.rs's copy is the only one any test build compiles.
                self.assertEqual([a.strip() for a in attributes[:1]], [NOT_TEST])
                self.assertIn(name, engine)
                engine_attributes, engine_line = engine[name]
                self.assertEqual([a.strip() for a in engine_attributes].count(TEST), 1)
                self.assertEqual([a for a in engine_attributes if a.strip() != TEST],
                                 [a for a in attributes if a.strip() != NOT_TEST])
                self.assertEqual(engine_line, line)

    def test_the_engine_cfg_test_modules_are_the_training_modules_and_the_test_only_ones(self):
        training = {name for name, _, _ in self.training}
        # Declared under exactly #[cfg(test)]; the cfg(all(test, ...)) modules are the engine's own tests.
        test_modules = {name for name, attributes, _ in self.engine if TEST in (a.strip() for a in attributes)}
        self.assertEqual(sorted(test_modules - training), sorted(TEST_ONLY))
        self.assertEqual(sorted(TEST_ONLY & training), [])

    def test_no_source_file_is_compiled_by_both_libraries_outside_tests(self):
        engine_files = walk(ENGINE_ROOT)
        training_files = walk(self.training_root)
        both = sorted(path.relative_to(ROOT).as_posix() for path in engine_files & training_files)
        self.assertEqual(both, [])
        # The walk reached every module file each root declares outside tests.
        for files, found in ((engine_files, [d for d in self.engine if not is_test_declaration(d[1])]),
                             (training_files, self.training)):
            for name, attributes, _ in found:
                if any(PATH.search(a) for a in attributes):
                    continue
                with self.subTest(module=name):
                    self.assertTrue({(SRC / f"{name}.rs").resolve(), (SRC / name / "mod.rs").resolve()} & files)

    def test_the_walk_follows_paths_and_includes_and_skips_test_items(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            src = Path(tmp).resolve()
            (src / "a").mkdir()
            (src / "lib.rs").write_text("pub mod a;\n#[cfg(test)]\nmod only_tests;\n", encoding="utf-8")
            (src / "only_tests.rs").write_text("", encoding="utf-8")
            (src / "a.rs").write_text('#[path = "shared.rs"]\nmod p;\nmod b;\n#[cfg(test)]\nmod t;\n'
                                      '#[cfg(test)]\nmod tests {\n    include!("inc.rs");\n}\n'
                                      '// mod in_comment;\nconst S: &str = "mod in_string;";\n',
                                      encoding="utf-8")
            for name in ("shared.rs", "inc.rs", "a/b.rs", "a/t.rs", "a/in_comment.rs", "a/in_string.rs"):
                (src / name).write_text("", encoding="utf-8")
            found = walk(src / "lib.rs")
            self.assertEqual(sorted(p.relative_to(src).as_posix() for p in found),
                             ["a.rs", "a/b.rs", "lib.rs", "shared.rs"])


if __name__ == "__main__":
    unittest.main()

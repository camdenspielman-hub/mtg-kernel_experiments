"""mtg-kernel's bins are gated behind the default-on tool-bins feature, except the ones tests run.

A test-only build (kbuild passes --no-default-features with the job's --features) links only the bins an
integration test runs through env!("CARGO_BIN_EXE_<name>"); default builds still build every bin. A test that
names a gated bin would not compile under such a build, and a gated bin left out here would be linked for
nothing, so this check reads the manifest and the bin sources without cargo.
"""
import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CRATE = ROOT / "mtg-kernel"


def manifest():
    return tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))


def discovered():
    """Bins Cargo's autodiscovery finds: src/bin/<name>.rs and src/bin/<name>/main.rs."""
    found = {}
    for path in sorted((CRATE / "src" / "bin").iterdir()):
        if path.is_file() and path.suffix == ".rs":
            found[path.stem] = f"src/bin/{path.name}"
        elif path.is_dir() and (path / "main.rs").is_file():
            found[path.name] = f"src/bin/{path.name}/main.rs"
    return found


def bins():
    """name -> (path, required features) of every bin target, declared or inferred."""
    declared = {entry["name"]: entry for entry in manifest().get("bin", [])}
    found = discovered()
    targets = {name: (path, []) for name, path in found.items() if name not in declared}
    for name, entry in declared.items():
        targets[name] = (entry.get("path", found.get(name)), entry.get("required-features", []))
    return targets


def run_by_tests():
    """Bins an integration test runs through env!("CARGO_BIN_EXE_<name>")."""
    names = set()
    for path in (CRATE / "tests").rglob("*.rs"):
        names.update(re.findall(r"CARGO_BIN_EXE_([A-Za-z0-9_-]+)", path.read_text(encoding="utf-8")))
    return names


def unnameable():
    """Bins whose own sources refuse any file, mtg-kernel/Cargo.toml among them, that names them.

    The card semantics table generator scans the repository for its own name and fails on any hit outside
    its directory, so it cannot get a [[bin]] table and stays ungated (one extra link per test build).
    """
    names = set()
    for name, (path, _) in bins().items():
        directory = (CRATE / path).parent
        if directory == CRATE / "src" / "bin":
            continue
        for source in directory.glob("*.rs"):
            text = source.read_text(encoding="utf-8")
            if '"mtg-kernel/Cargo.toml"' in text and f'"{name}"' in text:
                names.add(name)
    return names


class BinGatingTest(unittest.TestCase):
    def test_tool_bins_is_the_only_default_feature(self):
        features = manifest()["features"]
        self.assertEqual(features["default"], ["tool-bins"])
        self.assertEqual(features["tool-bins"], [])
        self.assertNotIn("autobins", manifest()["package"])

    def test_every_bin_outside_the_allow_list_requires_tool_bins(self):
        allowed = run_by_tests() | unnameable()
        ungated = sorted(name for name, (_, required) in bins().items()
                         if "tool-bins" not in required and name not in allowed)
        self.assertEqual(ungated, [], "add required-features = [\"tool-bins\"] (and a [[bin]] table if needed)")

    def test_bins_the_tests_run_are_ungated(self):
        targets = bins()
        for name in sorted(run_by_tests()):
            with self.subTest(name):
                self.assertIn(name, targets, "CARGO_BIN_EXE names a bin that does not exist")
                self.assertNotIn("tool-bins", targets[name][1])
        for name in sorted(unnameable()):
            with self.subTest(name):
                self.assertNotIn("tool-bins", targets[name][1])

    def test_declared_bins_keep_their_autodiscovered_paths(self):
        # A [[bin]] table for a file autodiscovery also finds must use the same name and path, so gating adds
        # no bin, drops none and moves none: the target set is still autodiscovery plus the declared extras.
        found = discovered()
        declared = manifest().get("bin", [])
        names = [entry["name"] for entry in declared]
        self.assertEqual(len(names), len(set(names)), "duplicate [[bin]] names")
        for entry in declared:
            with self.subTest(entry["name"]):
                path = entry.get("path", found.get(entry["name"]))
                self.assertIsNotNone(path)
                self.assertTrue((CRATE / path).is_file(), path)
                if entry["name"] in found:
                    self.assertEqual(path, found[entry["name"]])
                self.assertNotIn(path, [found[n] for n in found if n != entry["name"]])


if __name__ == "__main__":
    unittest.main()

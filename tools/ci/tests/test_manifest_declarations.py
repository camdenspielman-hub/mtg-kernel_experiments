"""Every bin and example source root under mtg-kernel/ is declared in exactly one package manifest.

The engine package (mtg-kernel/Cargo.toml) and the training package (mtg-kernel-train/Cargo.toml) both turn
auto-discovery off and list their bins and examples by path, and the training targets' sources stay under
mtg-kernel/. A new bin or example that neither manifest lists would silently never be built; one that both list
would be built twice under one name.
"""
import collections
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# The directories whose files and <dir>/main.rs are target roots, and the target kind each holds.
ROOT_DIRECTORIES = (("mtg-kernel/src/bin", "bin"), ("mtg-kernel/examples", "example"))
DEFAULT_DIRECTORY = {"bin": "src/bin", "example": "examples", "test": "tests", "bench": "benches"}


def members():
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    return {member: tomllib.loads((ROOT / member / "Cargo.toml").read_text(encoding="utf-8"))
            for member in workspace["members"]}


def declared_path(member, kind, target):
    """The source a target table names: its path, or Cargo's default <dir>/<name>.rs or <dir>/<name>/main.rs."""
    if "path" in target:
        return (ROOT / member / target["path"]).resolve()
    directory = ROOT / member / DEFAULT_DIRECTORY[kind]
    for candidate in (directory / f"{target['name']}.rs", directory / target["name"] / "main.rs"):
        if candidate.exists():
            return candidate.resolve()
    return None


def target_roots():
    """{(kind, path)} of every file a bin or example could be built from."""
    roots = set()
    for directory, kind in ROOT_DIRECTORIES:
        for entry in sorted((ROOT / directory).iterdir()):
            if entry.is_file() and entry.suffix == ".rs":
                roots.add((kind, entry.resolve()))
            elif entry.is_dir() and (entry / "main.rs").is_file():
                roots.add((kind, (entry / "main.rs").resolve()))
    return roots


class ManifestDeclarationTests(unittest.TestCase):
    def setUp(self):
        self.members = members()

    def test_the_packages_whose_targets_live_under_mtg_kernel_list_them(self):
        for member in ("mtg-kernel", "mtg-kernel-train"):
            self.assertIn(member, self.members)
            package = self.members[member]
            with self.subTest(package=member):
                self.assertIs(package["package"].get("autobins"), False)
                self.assertIs(package["package"].get("autoexamples"), False)

    def test_every_bin_and_example_root_is_declared_in_exactly_one_manifest(self):
        declared = collections.defaultdict(list)
        for member, package in self.members.items():
            for kind in ("bin", "example"):
                for target in package.get(kind, []):
                    path = declared_path(member, kind, target)
                    with self.subTest(package=member, target=f"{kind} {target['name']}"):
                        self.assertIsNotNone(path)
                        self.assertTrue(path.is_file(), path)
                    declared[(kind, path)].append(f"{member} {target['name']}")
        roots = target_roots()
        self.assertTrue(roots)
        for kind, path in sorted(roots):
            with self.subTest(root=f"{kind} {path.relative_to(ROOT).as_posix()}"):
                self.assertEqual(len(declared.get((kind, path), [])), 1, declared.get((kind, path)))
        for (kind, path), owners in declared.items():
            with self.subTest(declared=f"{kind} {path}"):
                self.assertEqual(len(owners), 1, owners)
                self.assertIn((kind, path), roots)

    def test_bin_and_example_names_are_unique_in_the_workspace(self):
        names = collections.Counter((kind, target["name"]) for package in self.members.values()
                                    for kind in ("bin", "example") for target in package.get(kind, []))
        self.assertEqual([name for name, count in names.items() if count > 1], [])

    def test_every_declared_integration_test_and_benchmark_exists(self):
        for member, package in self.members.items():
            for kind in ("test", "bench"):
                for target in package.get(kind, []):
                    with self.subTest(package=member, target=f"{kind} {target['name']}"):
                        path = declared_path(member, kind, target)
                        self.assertIsNotNone(path)
                        self.assertTrue(path.is_file(), path)


if __name__ == "__main__":
    unittest.main()

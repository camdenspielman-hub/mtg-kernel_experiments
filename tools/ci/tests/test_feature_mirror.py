"""The training package (mtg-kernel-train) mirrors the engine package's (mtg-kernel's) features.

Each training feature turns on the engine feature of the same name and implies what the engine feature implies
among the training package's own features and optional dependencies, so `--features X` selects the same code in
both packages, and a job that names a feature builds the same engine library whichever package it selects.
"""
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def manifest(member):
    return tomllib.loads((ROOT / member / "Cargo.toml").read_text(encoding="utf-8"))


def engine_dependency(training):
    """The key under which the training manifest depends on the engine package."""
    keys = [key for key, spec in training["dependencies"].items()
            if isinstance(spec, dict) and spec.get("package", key) == "mtg-kernel"]
    if len(keys) != 1:
        raise AssertionError(f"expected one dependency on the mtg-kernel package, found {keys}")
    return keys[0]


class FeatureMirrorTests(unittest.TestCase):
    def setUp(self):
        self.engine = manifest("mtg-kernel")
        self.training = manifest("mtg-kernel-train")
        self.dependency = engine_dependency(self.training)
        self.engine_features = self.engine.get("features", {})
        self.training_features = self.training.get("features", {})

    def test_the_training_package_depends_on_the_engine_package_by_path(self):
        spec = self.training["dependencies"][self.dependency]
        self.assertEqual(spec.get("path"), "../mtg-kernel")
        self.assertNotIn("features", spec)
        self.assertNotIn("default-features", spec)

    def test_both_packages_define_the_same_features(self):
        self.assertTrue(self.engine_features)
        self.assertEqual(sorted(self.training_features), sorted(self.engine_features))

    def test_every_training_feature_turns_on_the_engine_feature_of_the_same_name(self):
        for name, implied in self.training_features.items():
            with self.subTest(feature=name):
                self.assertIn(f"{self.dependency}/{name}", implied)
                others = [item for item in implied if item.startswith(f"{self.dependency}/")]
                self.assertEqual(others, [f"{self.dependency}/{name}"])

    def test_every_training_feature_implies_what_the_engine_feature_implies(self):
        for name, implied in self.training_features.items():
            engine_implied = self.engine_features.get(name, [])
            want = sorted(item for item in engine_implied
                          if item in self.training_features or item.startswith("dep:"))
            have = sorted(item for item in implied if not item.startswith(f"{self.dependency}/"))
            with self.subTest(feature=name):
                self.assertEqual(have, want)
                for item in engine_implied:
                    if item in self.engine_features:
                        self.assertIn(item, self.training_features)

    def test_every_optional_dependency_a_training_feature_turns_on_is_an_optional_training_dependency(self):
        for name, implied in self.training_features.items():
            for item in implied:
                if item.startswith("dep:"):
                    with self.subTest(feature=name, dependency=item):
                        spec = self.training["dependencies"].get(item[len("dep:"):])
                        self.assertIsInstance(spec, dict)
                        self.assertIs(spec.get("optional"), True)

    def test_every_required_feature_of_a_target_is_defined_in_its_package(self):
        for member, package in (("mtg-kernel", self.engine), ("mtg-kernel-train", self.training)):
            for kind in ("bin", "example", "test", "bench"):
                for target in package.get(kind, []):
                    for feature in target.get("required-features", []):
                        with self.subTest(package=member, target=f"{kind} {target['name']}"):
                            self.assertIn(feature, package.get("features", {}))


if __name__ == "__main__":
    unittest.main()

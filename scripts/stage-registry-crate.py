"""Prepare the crates.io package while keeping the Git dependency named hasami."""

import argparse
import json
import subprocess
import tarfile
import tomllib
from pathlib import Path


def main():
    """Extract Cargo's normalized source archive into a standalone package."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "destination", type=Path, help="new directory outside the workspace"
    )
    parser.add_argument("--allow-dirty", action="store_true", help="test local changes")
    args = parser.parse_args()
    metadata = json.loads(
        subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"]
        )
    )
    package = next(p for p in metadata["packages"] if p["name"] == "hasami")
    directory = f"hasami-{package['version']}"
    command = ["cargo", "package", "--locked", "-p", "hasami", "--no-verify"]
    if args.allow_dirty:
        command.append("--allow-dirty")
    subprocess.run(command, check=True)
    args.destination.mkdir(parents=True)
    archive = Path(metadata["target_directory"]) / "package" / f"{directory}.crate"
    with tarfile.open(archive) as crate:
        crate.extractall(args.destination, filter="data")
    staged = args.destination / directory
    # Cargo has already normalized the manifest and removed the Python workspace
    # member from the lockfile. Keep the library and binary targets named hasami.
    for filename in ("Cargo.toml", "Cargo.lock"):
        path = staged / filename
        contents = path.read_text(encoding="utf-8")
        expected = tomllib.loads(contents)
        packages = expected["package"]
        if filename == "Cargo.toml":
            packages = [packages]
        (original,) = [
            p for p in packages if p["name"] == "hasami" and "source" not in p
        ]
        original["name"] = "hasami-nlp"
        renamed = contents.replace('\nname = "hasami"\n', '\nname = "hasami-nlp"\n', 1)
        if tomllib.loads(renamed) != expected:
            parser.error(f"could not rename only the root package in {filename}")
        path.write_text(renamed, encoding="utf-8", newline="\n")
    (staged / "Cargo.toml.orig").unlink()
    (staged / ".cargo_vcs_info.json").unlink(missing_ok=True)


if __name__ == "__main__":
    main()

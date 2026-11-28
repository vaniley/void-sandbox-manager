#!/usr/bin/env python3
"""Measure end-to-end CLI timings using a temporary workspace."""
import argparse
import os
import statistics
import subprocess
import tempfile
from time import perf_counter


def main(cli):
    with tempfile.TemporaryDirectory(prefix="void-profile-benchmark-") as directory:
        env = os.environ | {"XDG_DATA_HOME": directory}

        def measure(*args):
            started = perf_counter()
            subprocess.run([cli, *args], env=env, stdin=subprocess.DEVNULL,
                           stdout=subprocess.DEVNULL, check=True, timeout=10)
            return 1000 * (perf_counter() - started)

        measure("profile", "list")
        created = 0
        for size in (10, 100, 1000):
            additions = [measure("profile", "create", f"Profile {index}", "firefox")
                         for index in range(created, size)]
            created = size
            samples = [measure("--json", "profile", "list") for _ in range(12)]
            print(f"{size:4d} profiles  create median {statistics.median(additions):6.2f} ms"
                  f"  list median {statistics.median(samples):6.2f} ms")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", default="target/release/void")
    main(parser.parse_args().cli)

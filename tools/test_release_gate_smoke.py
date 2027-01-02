# SPDX-FileCopyrightText: 2026 Lusoris <lusoris@pm.me>
# SPDX-License-Identifier: EUPL-1.2
"""Exercise the release workflow's milestone command without publishing anything."""

import subprocess
import sys
import unittest

import verify_preparation as preparation


class ReleaseGateSmokeTests(unittest.TestCase):
    def run_gate(self, milestone):
        return subprocess.run(
            [sys.executable, "tools/roadmap_state.py", milestone],
            cwd=preparation.ROOT,
            capture_output=True,
            text=True,
            timeout=10,
        )

    def test_release_state_is_one_line_from_the_committed_roadmap(self):
        rows = preparation.verify_roadmap()
        (release,) = [row for row in rows if row["id"] == "M13"]
        result = self.run_gate("M13")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, release["state"] + "\n")

    def test_unknown_or_partial_id_cannot_report_success(self):
        for name in ("M1", "unknown"):
            with self.subTest(name=name):
                result = self.run_gate(name)
                self.assertEqual(result.returncode, 1)
                self.assertEqual(result.stdout, "")
                self.assertIn("Unknown milestone", result.stderr)

"""端末の色指定と実際の Rust 集計行を含む小さい回帰サンプル。"""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from measure import log_text, summary, frames


class MeasureTests(unittest.TestCase):
    def test_read_colored_rust_log(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "workspace.log"
            path.write_bytes(b"\033[1mtest result: \033[32mok\033[0m. 1658 passed; 0 failed; 7 ignored;\n"
                             b"test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured;\n")
            output = log_text(path)
            self.assertIn("test result: ok.", output)
            self.assertEqual(summary(output), dict(passed=1676, failed=0, ignored=7))
            with self.assertRaises(ValueError):
                summary(output + "test result: FAILED. 0 passed; 1 failed; 0 ignored;")

    def test_missing_totals_do_not_pass(self):
        for raw in ("", "error", "0 failed", "\nRunning 42 tests\n"):
            with self.assertRaises(ValueError):
                summary(raw)

    def test_incomplete_or_blank_frames_are_rejected(self):
        with TemporaryDirectory() as tmp:
            output = Path(tmp)
            for i in range(13):
                (output / f"{i}.png").write_bytes(f"test{i}".encode())
            end = "completed step 38/38\n[katana-screenshot] done"
            text = "changed pixels: 15\n" * 4 + end
            self.assertEqual(len(frames(output, text)), 13)
            for bad in (text.replace("15", "0", 1), text.replace("38/38", "37/38"),
                        text.replace("done", "failed")):
                with self.assertRaises(ValueError):
                    frames(output, bad)
            (output / "12.png").write_bytes(b"")
            with self.assertRaises(ValueError):
                frames(output, text)


if __name__ == "__main__":
    unittest.main()

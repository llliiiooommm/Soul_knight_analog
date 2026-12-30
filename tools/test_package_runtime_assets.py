import tempfile
import unittest
from pathlib import Path

from tools.package_runtime_assets import prepare_destination


class PrepareDestinationTests(unittest.TestCase):
    def test_removes_stale_assets_only(self):
        with tempfile.TemporaryDirectory() as temporary:
            release = Path(temporary) / "release"
            assets = release / "assets"
            assets.mkdir(parents=True)
            stale = assets / "removed-source.png"
            stale.write_bytes(b"old")
            outside = release / "ASSET-LICENSE-STATUS.md"
            outside.write_text("keep", encoding="utf-8")

            prepare_destination(assets)

            self.assertFalse(stale.exists())
            self.assertEqual(outside.read_text(encoding="utf-8"), "keep")
            self.assertTrue(assets.is_dir())


if __name__ == "__main__":
    unittest.main()

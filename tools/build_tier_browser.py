"""Build a self-contained, offline tier browser from the native engine export."""
import json
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
snapshot = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8-sig"))
snapshot.pop("checks", None)
html = (root / "assets/tier-list.html").read_text(encoding="utf-8")
html = html.replace("__TIER_DATA__", json.dumps(snapshot, ensure_ascii=False).replace("</", "<\\/"))
html = html.replace("__TIER_MODEL__", (root / "assets/tier-model.js").read_text(encoding="utf-8"))
licenses = "\n\n".join((root / name).read_text(encoding="utf-8") for name in ["LICENSE", "data/WARDOGS-DATA-LICENSE.txt"])
html = html.replace("</html>", "<!--\n" + licenses + "\n--></html>")
Path(sys.argv[2]).write_text(html, encoding="utf-8")

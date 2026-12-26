"""改名前の原本の識別と、現在の GitHub API に照合するための URL の対応。"""

from document_host_io import decode, digest, read, require
from postpublication_source_binding import REPOSITORY

FORMER = "HiroyukiFuruno/KatanA"
V47_HOST = "5ae0ffd8ec9cb85feb873f1100347a8024b3fbedbc6ea890fb432b76d0f48b1f"
V47_RECORDER = "20829dff003885adb2c61ab8b76823d63d089d8782ebce3e3e064b57f597a6a4"
IDENTITIES = {
    "v0.22.45": "073bffd85a74f610356876a7586015998e23ce5e31a00c60009883ce5d815c53",
    "v0.22.46": "2c62f2059ab61f341b9b9b647fd28158b1df7abba1a7178598e06b291735f482",
    "v0.22.47": "f3fb98d3f6535cc9dc12cfb488b58019f496330e3fb021f540e67082a7be495b",
}


def receipt_repository(version, raw):
    return FORMER if version == "v0.22.47" and digest(raw) == V47_HOST else REPOSITORY


def producer_digest(root, version, raw):
    if receipt_repository(version, raw) == FORMER:
        return V47_RECORDER
    script = "record-published-artifact-download-v47.py" if version == "v0.22.47" else "record-published-artifact-download.py"
    return digest(read(root / "scripts/release" / script))


def asset_url(repository, version, name, url):
    if repository == FORMER:
        require(url == f"https://github.com/{FORMER}/releases/download/{version}/{name}",
                "archived asset URL differs")
        return f"https://github.com/{REPOSITORY}/releases/download/{version}/{name}"
    return url


def read_identity(path):
    raw = read(path)
    record = decode(raw)
    require(isinstance(record, dict), "canonical identity receipt missing")
    version = record.get("version")
    # 原本のバイト列はそのままに、APIとの比較用の値だけを変換する。
    if isinstance(version, str) and IDENTITIES.get(version) == digest(raw):
        for name, item in record["assets"].items():
            item["download_url"] = asset_url(FORMER, version, name, item["download_url"])
    return record

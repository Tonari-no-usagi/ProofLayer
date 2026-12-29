"""Review the complete host report against the exceptions documented in README."""

import json
import subprocess


# Restrict each exception to the reviewed crate version.
# 例外は確認済みのクレートとバージョンに限定する。
REVIEWED = {
    ("RUSTSEC-2023-0071", "rsa", "0.9.10"),
    ("RUSTSEC-2026-0344", "ruzstd", "0.7.3"),
    ("RUSTSEC-2025-0055", "tracing-subscriber", "0.2.25"),
}


def check_report(report, exit_code):
    vulnerabilities = report["vulnerabilities"]
    items = vulnerabilities["list"]
    # Never treat a broken audit or incomplete report as a clean scan.
    # 監査エラーや不完全な結果を成功扱いしない。
    if (
        vulnerabilities["count"] != len(items)
        or vulnerabilities["found"] != bool(items)
        or exit_code != int(bool(items))
    ):
        raise ValueError("Unexpected cargo audit status or report")
    found = {
        (item["advisory"]["id"], item["package"]["name"], item["package"]["version"])
        for item in items
    }
    if found != REVIEWED:
        raise ValueError(
            f"Review host audit changes. New: {sorted(found - REVIEWED)}. "
            f"Remove stale exceptions: {sorted(REVIEWED - found)}"
        )


if __name__ == "__main__":
    # cargo-audit exits with 1 when vulnerabilities are present.
    # 脆弱性がある場合、cargo-audit は終了コード 1 を返す。
    result = subprocess.run(["cargo", "audit", "--json"], stdout=subprocess.PIPE)
    report = json.loads(result.stdout)
    for kind, warnings in report["warnings"].items():
        print(f"Host audit warnings ({kind}): {len(warnings)}")
    check_report(report, result.returncode)
    for advisory, crate, version in sorted(REVIEWED):
        print(f"::warning::Temporary host exception {advisory} ({crate} {version})")

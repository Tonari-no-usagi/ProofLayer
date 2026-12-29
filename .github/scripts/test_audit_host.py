import unittest

from audit_host import REVIEWED, check_report


def report_for(entries):
    items = [
        {"advisory": {"id": advisory}, "package": {"name": name, "version": version}}
        for advisory, name, version in entries
    ]
    return {
        "vulnerabilities": {"found": bool(items), "count": len(items), "list": items},
        "warnings": {},
    }


class HostAuditTests(unittest.TestCase):
    def test_reviewed_findings(self):
        check_report(report_for(REVIEWED), int(bool(REVIEWED)))

    def test_additional_advisory(self):
        with self.assertRaisesRegex(ValueError, "TEST-NEW"):
            check_report(report_for(REVIEWED | {("TEST-NEW", "example", "1")}), 1)

    def test_changed_version_and_stale_exception(self):
        for entry in REVIEWED:
            remaining = REVIEWED - {entry}
            with self.assertRaises(ValueError):
                check_report(report_for(remaining), int(bool(remaining)))
            with self.assertRaisesRegex(ValueError, "changed"):
                check_report(report_for(remaining | {(*entry[:2], "changed")}), 1)

    def test_audit_error(self):
        with self.assertRaises(ValueError):
            check_report(report_for(REVIEWED), 2)

    def test_incomplete_report(self):
        report = report_for(REVIEWED)
        report["vulnerabilities"]["count"] += 1
        with self.assertRaises(ValueError):
            check_report(report, 1)


if __name__ == "__main__":
    unittest.main()

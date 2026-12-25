# Runtime test of an image with glidepane-demo (testimage): the boot unit
# runs `glidepane run` on the display and keeps running.
#   IMAGE_CLASSES += "testimage"
#   TEST_SUITES = "ping ssh glidepane"
from oeqa.runtime.case import OERuntimeTestCase
from oeqa.core.decorator.depends import OETestDepends
from oeqa.runtime.decorator.package import OEHasPackage


class GlidepaneTest(OERuntimeTestCase):
    @OETestDepends(["ssh.SSHTest.test_ssh"])
    @OEHasPackage(["glidepane-demo"])
    def test_glidepane_app_runs(self):
        status, out = self.target.run("ls /dev/dri")
        self.assertEqual(status, 0, msg="no DRM device: %s" % out)
        # the unit starts after udev settles; give it a little time
        status, out = self.target.run(
            "for i in $(seq 30); do systemctl is-active -q glidepane-app && break; sleep 1; done; "
            "systemctl is-active glidepane-app"
        )
        self.assertEqual(status, 0, msg="glidepane-app is not active: %s" % self._journal())
        status, out = self.target.run("sleep 5; systemctl show -p NRestarts --value glidepane-app")
        self.assertEqual(out.strip(), "0", msg="glidepane-app restarted: %s" % self._journal())
        status, out = self.target.run("journalctl -u glidepane-app --no-pager")
        self.assertIn('"first_frame":true', out, msg="no first frame on the display: %s" % out)

    def _journal(self):
        return self.target.run("journalctl -u glidepane-app --no-pager | tail -n 30")[1]

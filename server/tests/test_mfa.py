import json
import time

from test_web_auth import raw
from test_web_service import certificates, lab  # noqa: F401
from vpn4hound.web.access import Access, totp


SECRET = "JBSWY3DPEHPK3PXP"


def test_totp_is_required_only_for_bootstrap_and_accepts_current_window(tmp_path):
    access = Access("bootstrap", tmp_path / "audit.ndjson", SECRET)
    assert access.redeem("bootstrap") is None
    assert access.redeem("bootstrap", "000000") is None
    assert access.redeem("bootstrap", totp(SECRET, 1_700_000_000)) is None  # outside the current clock window
    now = int(time.time())
    sid = access.redeem("bootstrap", totp(SECRET, now))
    assert sid and access.redeem("bootstrap", totp(SECRET, now))
    invite = access.invite({"role": "auditor"})
    assert access.redeem(invite["path"].split("token=", 1)[1])


def test_mfa_bootstrap_endpoint_keeps_token_out_of_url_and_cookie(lab):
    with lab() as (ui, _proxy, _origin):
        ui.access.mfa_secret = SECRET
        headers = {"Content-Type": "application/json", "Origin": f"http://127.0.0.1:{ui.server_port}"}
        bad = raw(ui, "/api/auth/redeem", method="POST", headers=headers, body=json.dumps({"token": ui.token, "otp": "000000"}))
        assert bad[0] == 401
        good = raw(ui, "/api/auth/redeem", method="POST", headers=headers,
                   body=json.dumps({"token": ui.token, "otp": totp(SECRET)}))
        assert good[0] == 200 and ui.token not in good[2].decode()
        cookie = good[1]["Set-Cookie"].split(";", 1)[0]
        assert ui.token not in cookie and raw(ui, "/api/status", headers={"Cookie": cookie})[0] == 200

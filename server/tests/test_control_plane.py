import os

from vpn4hound.tunnel import config, contracts, crypto
from vpn4hound.tunnel.server import Server


class FakeSock:
    def __init__(self):
        self.out = []

    def sendto(self, data, address):
        self.out.append((data, address))


def test_server_negotiates_control_plane_and_deduplicates(tmp_path, monkeypatch):
    monkeypatch.setenv("VPN4HOUND_HOME", str(tmp_path))
    config.init_server()
    peer = config.add_peer("phone", "127.0.0.1:51821")
    read_fd, write_fd = os.pipe()
    sock = FakeSock()
    try:
        server = Server(config.load(), write_fd, sock)
        initiator = crypto.Initiator(crypto.unb64(peer["private_key"]), crypto.unb64(peer["server_public_key"]))
        server.on_udp(initiator.create(), ("1.2.3.4", 5555))
        session = initiator.consume(sock.out[-1][0])
        hello = contracts.encode("ClientHello", {"device_id": peer["device_id"], "credential_version": peer["credential_version"], "versions": [1, 2],
                                                   "capabilities": ["control.v1", "health"]}, 0)
        frame = session.encrypt(hello, crypto.MSG_CTRL)
        server.on_udp(frame, ("1.2.3.4", 5555))
        kind, payload = session.decrypt_frame(sock.out[-1][0])
        response = contracts.decode(payload)
        assert kind == crypto.MSG_CTRL
        assert response["type"] == "ServerHello" and response["body"]["version"] == 2
        sent = len(sock.out)
        server.on_udp(frame, ("1.2.3.4", 5555))
        assert len(sock.out) == sent
        stats = contracts.encode("FlowStats", {"flow_id": "flow-1", "process": "curl", "confidence": 1.0}, 1)
        server.on_udp(session.encrypt(stats, crypto.MSG_CTRL), ("1.2.3.4", 5555))
        assert next(iter(server.peers.values())).flow_stats["flow-1"]["process"] == "curl"
        assert server.status()["peers"][0]["attribution"]["flowCount"] == 1
    finally:
        os.close(read_fd)
        os.close(write_fd)

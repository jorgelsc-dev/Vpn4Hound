#!/usr/bin/env python3
"""Measured baseline of the server data path (no root, no network, no TUN device).

Runs the real Server against an in-memory peer: handshake, encrypt, decrypt, anti-spoofing, policy, mirror ring
and the TUN write (a pipe drained by a reader thread). Prints JSON with p50/p95/p99 per-packet latency, packets/s,
Mbit/s, CPU seconds, peak RSS and every drop counter. Thresholds must come from a stored baseline of this script on
the same machine, never from invented SLAs: `--baseline old.json --tolerance 0.3` fails when p95 or throughput
regress by more than 30 %.
"""
import argparse
import ipaddress
import json
import os
import resource
import sys
import tempfile
import threading
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from vpn4hound.tunnel import config, crypto  # noqa: E402
from vpn4hound.tunnel.server import Server  # noqa: E402


class Sock:
    def __init__(self):
        self.out = []

    def sendto(self, data, addr):
        self.out.append(data)

    def send(self, data):
        self.out.append(data)


def packet(src, dst, size):
    payload = bytes(max(0, size - 28))
    total = 28 + len(payload)
    header = bytes([0x45, 0]) + total.to_bytes(2, "big") + bytes(4) + bytes([64, 17]) + bytes(2)
    udp = (40000).to_bytes(2, "big") + (443).to_bytes(2, "big") + (8 + len(payload)).to_bytes(2, "big") + bytes(2)
    return header + ipaddress.ip_address(src).packed + ipaddress.ip_address(dst).packed + udp + payload


def percentile(values, share):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(len(ordered) * share))] if ordered else 0.0


def run(count=20000, size=1200, policy_rules=50):
    with tempfile.TemporaryDirectory() as home:
        os.environ.update(VPN4HOUND_HOME=home, VPN4HOUND_RUN=str(Path(home) / "run"), VPN4HOUND_DATA=str(Path(home) / "data"))
        config.init_server()
        client = config.add_peer("bench", "127.0.0.1:51821")
        rules = [{"id": f"r{i}", "action": "drop", "peers": ["bench"], "dst": [f"198.51.{i}.0/24"]} for i in range(policy_rules)]
        config._write(Path(home) / "policy.json", {"default": "allow", "rules": rules})
        reader, writer = os.pipe()
        drained = [0]

        def drain():
            while True:
                chunk = os.read(reader, 65536)
                if not chunk:
                    return
                drained[0] += 1
        threading.Thread(target=drain, daemon=True).start()
        server_sock, client_sock = Sock(), Sock()
        server = Server(config.load(), writer, server_sock)
        initiator = crypto.Initiator(crypto.unb64(client["private_key"]), crypto.unb64(client["server_public_key"]))
        server.on_udp(initiator.create(), ("127.0.0.1", 5555))
        session = initiator.consume(server_sock.out[-1])
        frames = [session.encrypt(packet(client["address"].split("/")[0], "93.184.216.34", size)) for _ in range(count)]
        latencies = []
        cpu0, wall0 = time.process_time(), time.perf_counter()
        for frame in frames:
            started = time.perf_counter_ns()
            server.on_udp(frame, ("127.0.0.1", 5555))
            latencies.append((time.perf_counter_ns() - started) / 1000)
        wall, cpu = time.perf_counter() - wall0, time.process_time() - cpu0
        os.close(writer)
        traffic = server.traffic
        return {"packets": count, "packetBytes": size, "policyRules": policy_rules,
                "latencyUs": {"p50": round(percentile(latencies, 0.50), 2), "p95": round(percentile(latencies, 0.95), 2),
                              "p99": round(percentile(latencies, 0.99), 2), "max": round(max(latencies), 2)},
                "packetsPerSecond": round(count / wall), "mbitPerSecond": round(count * size * 8 / wall / 1e6, 1),
                "cpuSeconds": round(cpu, 3), "peakRssMiB": round(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024, 1),
                "forwarded": server.peers[next(iter(server.peers))].rx // size,
                "drops": {key: traffic[key] for key in ("decryptRejected", "spoofRejected", "policyDropped", "tunWriteDropped", "mirrorDropped")}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--packets", type=int, default=20000)
    parser.add_argument("--size", type=int, default=1200)
    parser.add_argument("--baseline", help="previous JSON output to compare against")
    parser.add_argument("--tolerance", type=float, default=0.3)
    args = parser.parse_args(argv)
    result = run(args.packets, args.size)
    print(json.dumps(result, indent=2))
    if result["forwarded"] != args.packets or any(result["drops"].values()):
        sys.exit("FAIL: packets were dropped or not forwarded on an unsaturated path")
    if args.baseline:
        base = json.loads(Path(args.baseline).read_text())
        if result["latencyUs"]["p95"] > base["latencyUs"]["p95"] * (1 + args.tolerance):
            sys.exit("FAIL: p95 latency regressed beyond tolerance")
        if result["packetsPerSecond"] < base["packetsPerSecond"] * (1 - args.tolerance):
            sys.exit("FAIL: throughput regressed beyond tolerance")


if __name__ == "__main__":
    main()

"""Data-plane cost with healthy vs. stalled telemetry: per-packet p50/p95/p99, CPU and memory.

Usage: .venv/bin/python scripts/bench_dataplane.py [packets]
Runs only in-process (real crypto, fake socket); touches no network.
"""
import resource
import statistics
import sys
import threading
import time
import tracemalloc
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from vpn4hound_cli import client, crypto, telemetry  # noqa: E402


def run(packets, stalled):
    server_private, server_public = crypto.generate_keypair()
    private, public = crypto.generate_keypair()
    first = []

    class Socket:
        def send(self, message):
            if not first:
                first.append(message)  # keep only the handshake init; data packets are discarded

    write = (lambda _line: threading.Event().wait()) if stalled else (lambda _line: None)
    events = telemetry.Telemetry(write=write, maxsize=1024)
    peer = client.Client({"private_key": private, "server_public_key": server_public}, 0, Socket(),
                         lambda status, details: events.emit("STATE", {"status": status, **details}, critical=True),
                         lambda health: events.emit("HEALTH", health))
    peer.start_handshake()
    peer.on_udp(crypto.respond(crypto.unb64(server_private), first[0], {crypto.unb64(public): 0})[0])
    packet, samples = bytes(1380), []
    tracemalloc.start()
    cpu = time.process_time()
    for index in range(packets):
        started = time.perf_counter_ns()
        peer.on_tun(packet)
        if index % 10 == 0:  # 100x the real health rate, to stress the queue
            peer.on_health(peer.health())
        samples.append(time.perf_counter_ns() - started)
    cpu = time.process_time() - cpu
    peak = tracemalloc.get_traced_memory()[1]
    tracemalloc.stop()
    cuts = statistics.quantiles(samples, n=100)
    return {"p50_us": cuts[49] / 1000, "p95_us": cuts[94] / 1000, "p99_us": cuts[98] / 1000,
            "cpu_s": cpu, "peak_mem_kib": peak / 1024, "dropped": sum(events.dropped.values())}


if __name__ == "__main__":
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 20000
    print(f"{'telemetry':<10} {'p50 µs':>8} {'p95 µs':>8} {'p99 µs':>8} {'CPU s':>7} {'peak KiB':>9} {'dropped':>8}")
    for label, stalled in (("healthy", False), ("stalled", True)):
        r = run(count, stalled)
        print(f"{label:<10} {r['p50_us']:8.1f} {r['p95_us']:8.1f} {r['p99_us']:8.1f} {r['cpu_s']:7.2f} {r['peak_mem_kib']:9.0f} {r['dropped']:8}")
    print(f"max RSS: {resource.getrusage(resource.RUSAGE_SELF).ru_maxrss} KiB")

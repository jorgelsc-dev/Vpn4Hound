from vpn4hound_cli import attribution


def packet(src="10.77.0.2", dst="1.1.1.1", protocol=17, sport=1234, dport=53):
    import ipaddress
    payload = sport.to_bytes(2, "big") + dport.to_bytes(2, "big")
    total = 20 + len(payload)
    header = bytearray(20)
    header[0], header[2:4], header[9] = 0x45, total.to_bytes(2, "big"), protocol
    header[12:16], header[16:20] = ipaddress.ip_address(src).packed, ipaddress.ip_address(dst).packed
    return bytes(header) + payload


def test_parse_ipv4_flow_is_stable_and_rejects_fragments():
    flow = attribution.parse_ipv4(packet())
    assert flow.protocol == "udp" and flow.src_port == 1234 and flow.dst_port == 53
    assert flow.flow_id == attribution.parse_ipv4(packet()).flow_id
    fragmented = bytearray(packet())
    fragmented[7] = 0x01
    assert attribution.parse_ipv4(bytes(fragmented)) is None


def test_unknown_process_is_explicit(monkeypatch):
    monkeypatch.setattr(attribution, "_socket_inodes", lambda _flow: set())
    result = attribution.Attributor().lookup(attribution.parse_ipv4(packet()), now=10)
    assert result["process"] == "unknown" and result["confidence"] == 0.0


def test_cache_can_be_invalidated_after_process_or_socket_lifecycle_change(monkeypatch):
    flow = attribution.parse_ipv4(packet())
    calls = []
    monkeypatch.setattr(attribution, "_socket_inodes", lambda _flow: calls.append(1) or set())
    cache = attribution.Attributor(ttl=30)
    cache.lookup(flow, now=10)
    cache.lookup(flow, now=11)
    assert len(calls) == 1
    cache.invalidate(flow)
    cache.lookup(flow, now=12)
    assert len(calls) == 2

"""CA local y certificados por host. Claves en un directorio 0700 con ficheros 0600 (sin temporales en /tmp)."""
import ipaddress
import os
import shutil
import ssl
import tempfile
import threading
import time
from collections import OrderedDict
from datetime import datetime, timedelta, timezone
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import rsa
from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID

MAX_CONTEXTS = 512        # LRU bound; an evicted host is re-issued on demand (one signature, no new RSA key)
CONTEXT_TTL = 24 * 3600   # re-issue daily so a long-running proxy never serves an expired forged certificate


def _write(path: Path, data: bytes) -> None:
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "wb") as f:
        f.write(data)


def _pem_key(key) -> bytes:
    return key.private_bytes(serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption())


def public_pem(directory: Path) -> bytes:
    """Export only the certificate; existing exports need no CA private key."""
    path = Path(directory) / "ca.pem"
    pem = path.read_bytes() if path.exists() else CA(directory).pem
    try:
        cert = x509.load_pem_x509_certificate(pem)
        if not cert.extensions.get_extension_for_class(x509.BasicConstraints).value.ca:
            raise ValueError
    except (ValueError, x509.ExtensionNotFound):
        raise ValueError("El certificado público de la CA no es válido.") from None
    # Reserializing prevents appended private material from reaching stdout.
    return cert.public_bytes(serialization.Encoding.PEM)


class CA:
    def __init__(self, directory: Path, name: str = "Vpn4hound CA"):
        self.name = name
        self.dir = Path(directory)
        self.dir.mkdir(parents=True, exist_ok=True, mode=0o700)
        (self.dir / "hosts").mkdir(exist_ok=True, mode=0o700)
        self._lock = threading.Lock()
        self._ctx: OrderedDict[tuple, tuple[float, ssl.SSLContext]] = OrderedDict()
        self._leaf_key = None
        self._sweep()
        if not (self.dir / "ca.pem").exists():
            self._create()
        self.cert = x509.load_pem_x509_certificate((self.dir / "ca.pem").read_bytes())
        self._key = serialization.load_pem_private_key((self.dir / "ca.key").read_bytes(), None)

    def _sweep(self) -> None:
        """Per-host files are only a transient hand-off to ssl; drop legacy ones and stale crash leftovers."""
        for path in (self.dir / "hosts").iterdir():
            try:
                if path.is_dir() and not path.is_symlink():
                    if path.stat().st_mtime < time.time() - 3600:  # another process may be mid-issue
                        shutil.rmtree(path, ignore_errors=True)
                else:
                    path.unlink()
            except OSError:
                pass

    def _create(self) -> None:
        key = rsa.generate_private_key(65537, 3072)
        name = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, self.name)])
        now = datetime.now(timezone.utc)
        cert = (x509.CertificateBuilder().subject_name(name).issuer_name(name).public_key(key.public_key())
                .serial_number(x509.random_serial_number()).not_valid_before(now - timedelta(minutes=5))
                .not_valid_after(now + timedelta(days=825))
                .add_extension(x509.BasicConstraints(ca=True, path_length=0), critical=True)
                .add_extension(x509.SubjectKeyIdentifier.from_public_key(key.public_key()), critical=False)
                .add_extension(x509.KeyUsage(False, False, False, False, False, True, True, False, False), critical=True)
                .sign(key, hashes.SHA256()))
        _write(self.dir / "ca.key", _pem_key(key))
        _write(self.dir / "ca.pem", cert.public_bytes(serialization.Encoding.PEM))

    @property
    def pem(self) -> bytes:
        return (self.dir / "ca.pem").read_bytes()

    def server_context(self, host: str, alpn=("http/1.1",)) -> ssl.SSLContext:
        """Contexto TLS servidor con un certificado forjado para `host` (caché LRU con TTL)."""
        with self._lock:
            key, now = (host, tuple(alpn)), time.monotonic()
            hit = self._ctx.get(key)
            if not hit or now - hit[0] >= CONTEXT_TTL:
                hit = self._ctx[key] = (now, self._issue(host, alpn))
            self._ctx.move_to_end(key)
            while len(self._ctx) > MAX_CONTEXTS:
                self._ctx.popitem(last=False)
            return hit[1]

    def _issue(self, host: str, alpn) -> ssl.SSLContext:
        try:
            san = x509.IPAddress(ipaddress.ip_address(host))
        except ValueError:
            san = x509.DNSName(host)
        if self._leaf_key is None:  # one leaf key per CA: unique SNIs cost a signature, not an RSA keygen
            self._leaf_key = rsa.generate_private_key(65537, 2048)
        key = self._leaf_key
        now = datetime.now(timezone.utc)
        cert = (x509.CertificateBuilder().subject_name(x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, host[:64])]))
                .issuer_name(self.cert.subject).public_key(key.public_key())
                .serial_number(x509.random_serial_number()).not_valid_before(now - timedelta(minutes=5))
                .not_valid_after(now + timedelta(days=90))
                .add_extension(x509.SubjectAlternativeName([san]), critical=False)
                .add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), critical=False)
                .add_extension(x509.BasicConstraints(ca=False, path_length=None), critical=True)
                .add_extension(x509.SubjectKeyIdentifier.from_public_key(key.public_key()), critical=False)
                .add_extension(x509.AuthorityKeyIdentifier.from_issuer_public_key(self._key.public_key()), critical=False)
                .sign(self._key, hashes.SHA256()))
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.minimum_version = ssl.TLSVersion.TLSv1_2
        ctx.set_alpn_protocols(list(alpn))
        # ssl only loads from files: use a private (0700) temp dir that is gone as soon as the context holds the key.
        with tempfile.TemporaryDirectory(dir=self.dir / "hosts", prefix="issue-") as tmp:
            key_path, cert_path = Path(tmp, "leaf.key"), Path(tmp, "leaf.pem")
            _write(key_path, _pem_key(key))
            _write(cert_path, cert.public_bytes(serialization.Encoding.PEM))
            ctx.load_cert_chain(cert_path, key_path)
        return ctx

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


def _fingerprint(cert) -> str:
    return cert.fingerprint(hashes.SHA256()).hex(":").upper()


def ca_info(directory: Path) -> dict:
    """Public inventory of the active, staged (next) and previous inspection CAs; never touches private keys."""
    directory, now = Path(directory), datetime.now(timezone.utc)
    info = {}
    for label, path in (("active", directory / "ca.pem"), ("next", directory / "next" / "ca.pem"), ("previous", directory / "previous" / "ca.pem")):
        if path.exists():
            cert = x509.load_pem_x509_certificate(path.read_bytes())
            info[label] = {"fingerprintSha256": _fingerprint(cert), "serial": format(cert.serial_number, "x"),
                           "subject": cert.subject.rfc4514_string(), "notBefore": cert.not_valid_before_utc.isoformat(),
                           "notAfter": cert.not_valid_after_utc.isoformat(), "expired": cert.not_valid_after_utc <= now,
                           "privateKey": (path.parent / "ca.key").exists()}
    return info


def rotate(directory: Path, step: str) -> dict:
    """Planned rotation with an explicit transition: "prepare" stages a new CA in next/ so clients can trust it
    first; "activate" makes it active (the old one moves to previous/, MITM must restart); "retire" deletes the
    previous private key (its public certificate stays in the inventory)."""
    directory = Path(directory)
    nxt, prev = directory / "next", directory / "previous"
    if step == "prepare":
        if (nxt / "ca.pem").exists():
            raise ValueError("A staged CA already exists; activate it first.")
        nxt.mkdir(mode=0o700, exist_ok=True)
        _create_ca(nxt, f"Vpn4hound CA {datetime.now(timezone.utc):%Y-%m-%d}")
    elif step == "activate":
        if not (nxt / "ca.pem").exists():
            raise ValueError("No staged CA: run prepare and install its public certificate on clients first.")
        if (prev / "ca.key").exists():
            raise ValueError("Retire the previous CA before activating another one.")
        prev.mkdir(mode=0o700, exist_ok=True)
        for name in ("ca.pem", "ca.key"):
            shutil.copy2(directory / name, prev / name)
        _finish_activation(directory)
    elif step == "retire":
        (prev / "ca.key").unlink(missing_ok=True)
    else:
        raise ValueError("Rotation step must be prepare, activate or retire.")
    return ca_info(directory)


def _finish_activation(directory: Path) -> None:
    # Key first, then certificate; CA() completes an interrupted activation from next/.
    if (directory / "next" / "ca.key").exists():
        os.replace(directory / "next" / "ca.key", directory / "ca.key")
    os.replace(directory / "next" / "ca.pem", directory / "ca.pem")
    (directory / "next").rmdir()


def _create_ca(directory: Path, name: str) -> None:
    key = rsa.generate_private_key(65537, 3072)
    subject = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, name)])
    now = datetime.now(timezone.utc)
    cert = (x509.CertificateBuilder().subject_name(subject).issuer_name(subject).public_key(key.public_key())
            .serial_number(x509.random_serial_number()).not_valid_before(now - timedelta(minutes=5))
            .not_valid_after(now + timedelta(days=825))
            .add_extension(x509.BasicConstraints(ca=True, path_length=0), critical=True)
            .add_extension(x509.SubjectKeyIdentifier.from_public_key(key.public_key()), critical=False)
            .add_extension(x509.KeyUsage(False, False, False, False, False, True, True, False, False), critical=True)
            .sign(key, hashes.SHA256()))
    _write(directory / "ca.key", _pem_key(key))
    _write(directory / "ca.pem", cert.public_bytes(serialization.Encoding.PEM))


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
        self.stats = {"issued": 0, "evicted": 0, "errors": 0}
        if not (self.dir / "ca.pem").exists():
            _create_ca(self.dir, self.name)
        if (self.dir / "ca.key").stat().st_mode & 0o077:
            # Fail closed: a key others could read may already be copied; rotate instead of trusting it.
            raise PermissionError(f"{self.dir / 'ca.key'} is readable by other users; the inspection CA may be "
                                  "compromised. Fix its permissions or rotate the CA (mitm ca-rotate).")
        self._key = serialization.load_pem_private_key((self.dir / "ca.key").read_bytes(), None)
        next_pem = self.dir / "next" / "ca.pem"
        if next_pem.exists() and not (self.dir / "next" / "ca.key").exists():
            if x509.load_pem_x509_certificate(next_pem.read_bytes()).public_key() == self._key.public_key():
                _finish_activation(self.dir)  # crash between the two renames of an activation
        self.cert = x509.load_pem_x509_certificate((self.dir / "ca.pem").read_bytes())
        if self.cert.public_key() != self._key.public_key():
            raise ValueError("Inspection CA certificate and key do not match; restore it or rotate the CA.")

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

    @property
    def pem(self) -> bytes:
        return (self.dir / "ca.pem").read_bytes()

    def server_context(self, host: str, alpn=("http/1.1",)) -> ssl.SSLContext:
        """Contexto TLS servidor con un certificado forjado para `host` (caché LRU con TTL)."""
        with self._lock:
            key, now = (host, tuple(alpn)), time.monotonic()
            hit = self._ctx.get(key)
            if not hit or now - hit[0] >= CONTEXT_TTL:
                if self.cert.not_valid_after_utc <= datetime.now(timezone.utc):
                    self.stats["errors"] += 1  # fail closed: never forge with an expired CA, never fall back to plaintext
                    raise ssl.SSLError("Inspection CA expired; rotate it (mitm ca-rotate).")
                try:
                    hit = self._ctx[key] = (now, self._issue(host, alpn))
                except Exception:
                    self.stats["errors"] += 1
                    raise
                self.stats["issued"] += 1
            self._ctx.move_to_end(key)
            while len(self._ctx) > MAX_CONTEXTS:
                self._ctx.popitem(last=False)
                self.stats["evicted"] += 1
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

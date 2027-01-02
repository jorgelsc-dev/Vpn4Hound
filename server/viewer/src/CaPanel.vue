<script setup>
import { computed } from 'vue';
import { live } from './store.js';

const rejected = computed(() => Object.entries(live.inspection?.coverage?.clientTlsRejected || {}));
const COMMANDS = `# System store and curl
sudo cp vpn4hound-server-ca.pem /usr/local/share/ca-certificates/vpn4hound.crt && sudo update-ca-certificates

# Chrome / Chromium (NSS, needs libnss3-tools)
certutil -A -n Vpn4Hound -t "C,," -i vpn4hound-server-ca.pem -d sql:$HOME/.pki/nssdb

# Firefox (replace <profile>)
certutil -A -n Vpn4Hound -t "C,," -i vpn4hound-server-ca.pem -d sql:$HOME/.mozilla/firefox/<profile>

# Node.js tools such as Claude Code (no system store needed)
export NODE_EXTRA_CA_CERTS=$HOME/vpn4hound-server-ca.pem

# One-off check
curl --cacert vpn4hound-server-ca.pem https://example.com`;
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>Public CA · client trust</h3></div>
    <v-btn color="primary" href="/ca.pem" download="vpn4hound-server-ca.pem">Download public CA</v-btn>
    <v-alert v-for="[client, count] in rejected" :key="client" type="warning" variant="tonal" density="compact" class="mt-3">{{ client }} refused {{ count }} handshakes: the CA is not trusted there, or the app pins its certificate.</v-alert>
    <pre class="v4h-pre">{{ COMMANDS }}</pre>
    <p class="v4h-muted v4h-note">Never share the CA key: only this public certificate is downloadable. Remove it from the client when you finish testing.</p>
  </section>
</template>

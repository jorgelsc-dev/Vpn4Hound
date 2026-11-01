<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { GROUPS } from './schema.js';
import { act, live } from './store.js';

const props = defineProps({group: String, fields: Array, title: String});
const spec = computed(() => GROUPS[props.group]);
const form = reactive({}), saving = ref(false);
const defs = computed(() => props.fields.map(key => ({key, ...spec.value.fields[key]})));
const remote = computed(() => {
  if (!live.state) return null;
  const values = spec.value.read(live.state);
  return Object.fromEntries(defs.value.map(({key, toForm}) => [key, toForm ? toForm(values[key]) : values[key] ?? '']));
});
const locked = computed(() => live.state && spec.value.locked?.(live.state) || '');
const dirty = computed(() => remote.value ? defs.value.filter(({key}) => String(form[key] ?? '') !== String(remote.value[key] ?? '')) : []);

// Follow the server while the form is clean; never overwrite what is being typed.
watch(remote, (next, previous) => {
  if (!next) return;
  for (const {key} of defs.value) if (!(key in form) || String(form[key]) === String(previous?.[key] ?? form[key])) form[key] = next[key];
}, {immediate: true});

async function save() {
  saving.value = true;
  const body = Object.fromEntries(dirty.value.map(({key, toApi}) => [key, toApi ? toApi(form[key]) : typeof form[key] === 'string' ? form[key].trim() : form[key]]));
  if (await act(spec.value.path, body)) for (const {key} of defs.value) form[key] = remote.value?.[key] ?? form[key];
  saving.value = false;
}
const reset = () => { for (const {key} of dirty.value) form[key] = remote.value[key]; };
</script>

<template>
  <section class="v4h-panel">
    <div class="v4h-panel-head"><h3>{{ title }}</h3><v-chip v-if="dirty.length" size="x-small" color="warning" variant="tonal">{{ dirty.length }} unsaved</v-chip></div>
    <v-alert v-if="locked" type="info" variant="tonal" density="compact" class="mb-3">{{ locked }}</v-alert>
    <div class="v4h-fields">
      <template v-for="field in defs" :key="field.key">
        <v-switch v-if="field.type === 'switch'" v-model="form[field.key]" :label="field.label" :hint="field.hint" persistent-hint color="primary" :disabled="!!locked || !live.state" inset />
        <v-textarea v-else-if="field.type === 'lines'" v-model="form[field.key]" :label="field.label" :hint="field.hint" :placeholder="field.placeholder" rows="4" auto-grow persistent-hint :disabled="!!locked || !live.state" />
        <v-text-field v-else v-model="form[field.key]" :label="field.label" :hint="field.hint" :placeholder="field.placeholder" :type="field.type || 'text'" :min="field.min" :max="field.max" :maxlength="field.maxlength" persistent-hint :disabled="!!locked || !live.state" />
      </template>
    </div>
    <div class="v4h-actions"><v-btn color="primary" :loading="saving" :disabled="!dirty.length || !!locked" @click="save">Save</v-btn><v-btn variant="text" :disabled="!dirty.length" @click="reset">Revert</v-btn></div>
  </section>
</template>

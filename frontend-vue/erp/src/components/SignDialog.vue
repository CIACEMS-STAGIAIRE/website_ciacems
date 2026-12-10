<script setup lang="ts">
import { ref, watch } from 'vue'
import { api, ApiError } from '../api'
import type { SignatureRequest } from '../types'
import Icon from './Icon.vue'
import Modal from './Modal.vue'

// Signature d'un ou plusieurs documents du parapheur : le mot de passe du compte est
// redemandé à chaque fois.
const props = defineProps<{ requests: SignatureRequest[] }>()
const emit = defineEmits<{ close: []; signed: [requests: SignatureRequest[]] }>()

const password = ref('')
const comment = ref('')
const busy = ref(false)
const error = ref('')

watch(
  () => props.requests.length,
  () => {
    password.value = ''
    comment.value = ''
    error.value = ''
  },
)

async function sign() {
  busy.value = true
  error.value = ''
  try {
    const r = await api<{ signed: SignatureRequest[] }>('/signatures/sign', {
      body: { ids: props.requests.map((x) => x.id), password: password.value, comment: comment.value.trim() || null },
    })
    password.value = ''
    emit('signed', r.signed)
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'La signature a échoué.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <Modal :open="requests.length > 0" :title="requests.length > 1 ? `Signer ${requests.length} documents` : 'Signer le document'" @close="emit('close')">
    <form class="sign" novalidate @submit.prevent="sign">
      <ul class="docs">
        <li v-for="r in requests" :key="r.id">
          <span class="pdf">PDF</span>
          <div>
            <b>{{ r.title }}</b>
            <small>{{ r.reference }} · {{ r.pages }} page{{ r.pages > 1 ? 's' : '' }}{{ r.version > 1 ? ` · version ${r.version}` : '' }}</small>
          </div>
          <a :href="`/api/signatures/${r.id}/file`" target="_blank" rel="noopener" class="read"><Icon name="eye" :size="16" /> Lire</a>
        </li>
      </ul>
      <label class="field">
        <span>Mot de passe de votre compte</span>
        <input v-model="password" type="password" autocomplete="current-password" required />
        <small>Il confirme que c’est bien vous qui signez.</small>
      </label>
      <label class="field">
        <span>Commentaire <em>(facultatif)</em></span>
        <input v-model="comment" maxlength="500" placeholder="Bon pour accord, lu et approuvé…" />
      </label>
      <p class="legal">
        Un pied de page « Signé électroniquement » est ajouté à chaque page et un certificat est joint en dernière page
        (date, heure, adresse IP, empreinte du document). Le fichier d’origine reste intact. La copie signée est classée dans Documents.
      </p>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <div class="form-actions">
        <button type="button" class="btn ghost" @click="emit('close')">Annuler</button>
        <button class="btn" :disabled="busy || !password">
          <Icon name="pen" :size="16" /> {{ busy ? 'Signature…' : requests.length > 1 ? `Signer les ${requests.length}` : 'Signer' }}
        </button>
      </div>
    </form>
  </Modal>
</template>

<style scoped>
.sign { display: grid; gap: 16px; }
.docs { list-style: none; display: grid; gap: 8px; max-height: 240px; overflow: auto; padding: 0; margin: 0; }
.docs li { display: flex; align-items: center; gap: 12px; background: var(--frame); border-radius: 14px; padding: 10px 12px; }
.docs div { flex: 1; min-width: 0; }
.docs b { display: block; font-weight: 600; font-size: 14.5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.docs small { color: var(--muted); font-size: 12.5px; }
.pdf { flex: none; width: 38px; height: 38px; border-radius: 10px; background: var(--surface); display: grid; place-items: center; font-size: 10px; font-weight: 700; color: var(--muted); }
.read { display: inline-flex; align-items: center; gap: 6px; font-size: 13px; color: var(--blue); text-decoration: none; font-weight: 500; }
.legal { font-size: 13px; color: var(--muted); line-height: 1.5; background: var(--frame); border-radius: 14px; padding: 12px 14px; }
.field em { font-style: normal; color: var(--soft); font-weight: 400; }
.form-actions .btn { display: inline-flex; align-items: center; gap: 8px; }
</style>

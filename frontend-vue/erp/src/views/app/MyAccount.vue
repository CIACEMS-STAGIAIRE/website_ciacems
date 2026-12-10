<script setup lang="ts">
import { computed, ref } from 'vue'
import { api, ApiError, roleLabels } from '../../api'
import { currentUser } from '../../session'
import PasswordRules from '../PasswordRules.vue'
import './workspace.css'

const current = ref('')
const next = ref('')
const confirm = ref('')
const busy = ref(false)
const done = ref('')
const error = ref('')
const mismatch = computed(() => confirm.value.length > 0 && confirm.value !== next.value)

async function submit() {
  busy.value = true
  error.value = done.value = ''
  try {
    const r = await api<{ message: string }>('/auth/password/change', {
      body: { current_password: current.value, new_password: next.value },
    })
    done.value = r.message
    current.value = next.value = confirm.value = ''
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <section>
    <header class="ws-head">
      <div>
        <h1>Mon compte</h1>
        <p>{{ currentUser!.email }}, {{ roleLabels[currentUser!.role] }}</p>
      </div>
    </header>
    <form class="panel form" novalidate @submit.prevent="submit">
      <h2>Changer de mot de passe</h2>
      <p class="hint">Vos autres sessions (téléphone, autre ordinateur) seront fermées. Un email de confirmation vous sera envoyé.</p>
      <p v-if="done" class="notice ok" role="status">{{ done }}</p>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <label class="field">
        <span>Mot de passe actuel</span>
        <input v-model="current" type="password" autocomplete="current-password" required />
      </label>
      <label class="field">
        <span>Nouveau mot de passe</span>
        <input v-model="next" type="password" autocomplete="new-password" required />
      </label>
      <PasswordRules :password="next" />
      <label class="field">
        <span>Confirmez le nouveau mot de passe</span>
        <input v-model="confirm" type="password" autocomplete="new-password" required />
        <small v-if="mismatch" style="color: var(--danger)">Les deux mots de passe ne sont pas identiques.</small>
      </label>
      <button class="btn" type="submit" :disabled="busy || !current || !next || next !== confirm">
        {{ busy ? 'Enregistrement…' : 'Changer le mot de passe' }}
      </button>
    </form>
  </section>
</template>

<style scoped>
.form { max-width: 520px; display: grid; gap: 18px; }
.form h2 { font-size: 20px; font-weight: 600; }
.hint { color: var(--muted); font-size: 14px; line-height: 1.55; margin-top: -10px; }
.form .btn { justify-self: start; }
</style>

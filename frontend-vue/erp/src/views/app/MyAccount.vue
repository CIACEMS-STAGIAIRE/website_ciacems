<script setup lang="ts">
import { computed, ref } from 'vue'
import { api, ApiError, roleLabels } from '../../api'
import { rememberPassword } from '../../credentials'
import { currentUser } from '../../session'
import PasswordRules from '../PasswordRules.vue'
import SecurityCard from '../../components/SecurityCard.vue'
import SessionsCard from '../../components/SessionsCard.vue'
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
    void rememberPassword(currentUser.value!.email, next.value, currentUser.value!.full_name)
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
    <header class="ws-head rise d1">
      <h1>Mon compte</h1>
      <p>{{ currentUser!.email }} · {{ roleLabels[currentUser!.role] }}</p>
    </header>
    <div class="ws-layout">
    <div>
    <form class="card form rise d2" novalidate @submit.prevent="submit">
      <h2>Changer de mot de passe</h2>
      <p class="hint">Vos autres sessions (téléphone, autre ordinateur) seront fermées. Un email de confirmation vous sera envoyé.</p>
      <p v-if="done" class="notice ok" role="status">{{ done }}</p>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <!-- Identifiant du compte, caché : le navigateur range le nouveau mot de passe sous ce compte. -->
      <input name="email" type="email" autocomplete="username" :value="currentUser!.email" readonly hidden />
      <label class="field">
        <span>Mot de passe actuel</span>
        <input id="current-password" v-model="current" name="current-password" type="password" autocomplete="current-password" required />
      </label>
      <label class="field">
        <span>Nouveau mot de passe</span>
        <input id="new-password" v-model="next" name="new-password" type="password" autocomplete="new-password" required />
      </label>
      <PasswordRules :password="next" />
      <label class="field">
        <span>Confirmez le nouveau mot de passe</span>
        <input id="confirm-password" v-model="confirm" name="confirm-password" type="password" autocomplete="new-password" required />
        <small v-if="mismatch" style="color: var(--danger)">Les deux mots de passe ne sont pas identiques.</small>
      </label>
      <button class="btn" type="submit" :disabled="busy || !current || !next || next !== confirm">
        {{ busy ? 'Enregistrement…' : 'Changer le mot de passe' }}
      </button>
    </form>
    <SessionsCard />
    </div>
    <aside class="ws-aside"><SecurityCard /></aside>
    </div>
  </section>
</template>

<style scoped>
.form { display: grid; gap: 20px; max-width: 640px; }
.form h2 { font-size: 22px; font-weight: 650; letter-spacing: -.02em; }
.hint { color: var(--muted); font-size: 14px; line-height: 1.55; margin-top: -10px; }
.form .btn { justify-self: start; }
</style>

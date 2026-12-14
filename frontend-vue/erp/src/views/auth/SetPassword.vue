<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { api, ApiError } from '../../api'
import { rememberPassword } from '../../credentials'
import PasswordRules from '../PasswordRules.vue'
import './form.css'

const props = defineProps<{ mode: 'invite' | 'reset' }>()

// Le jeton est dans le fragment (#token=…) : il n'est jamais envoyé au serveur web
// ni dans l'en-tête Referer. On l'efface aussitôt de la barre d'adresse.
const token = ref('')
onMounted(() => {
  token.value = new URLSearchParams(location.hash.slice(1)).get('token') ?? ''
  history.replaceState(null, '', location.pathname)
  // Compte du lien : affiché, et indispensable au navigateur pour ranger le nouveau mot de passe.
  if (token.value) {
    api<{ email: string }>('/auth/password/token', { body: { token: token.value } })
      .then((r) => (email.value = r.email))
      .catch((e) => (expired.value = e instanceof ApiError ? e.message : ''))
  }
})
const email = ref('')
const expired = ref('')

const password = ref('')
const confirm = ref('')
const busy = ref(false)
const done = ref('')
const error = ref('')
const mismatch = computed(() => confirm.value.length > 0 && confirm.value !== password.value)

async function submit() {
  if (mismatch.value) return
  busy.value = true
  error.value = ''
  try {
    const r = await api<{ message: string }>('/auth/password/set', { body: { token: token.value, password: password.value } })
    done.value = r.message
    if (email.value) void rememberPassword(email.value, password.value)
    password.value = confirm.value = ''
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <form class="auth-form" method="post" novalidate @submit.prevent="submit">
    <h1>{{ props.mode === 'invite' ? 'Bienvenue chez CIACEMS' : 'Nouveau mot de passe' }}</h1>
    <template v-if="done">
      <p class="notice ok" role="status">{{ done }}</p>
      <RouterLink class="btn" to="/connexion">Se connecter</RouterLink>
    </template>
    <template v-else-if="expired">
      <p class="notice error" role="alert">{{ expired }}</p>
      <div class="row"><RouterLink to="/mot-de-passe-oublie">Demander un nouveau lien</RouterLink></div>
    </template>
    <template v-else-if="!token">
      <p class="notice error" role="alert">Ce lien est incomplet. Ouvrez-le directement depuis l'email reçu, ou demandez-en un nouveau.</p>
      <div class="row"><RouterLink to="/mot-de-passe-oublie">Demander un nouveau lien</RouterLink></div>
    </template>
    <template v-else>
      <p class="lead">
        {{ props.mode === 'invite' ? 'Choisissez le mot de passe de votre compte ERP.' : 'Choisissez un nouveau mot de passe. Toutes vos sessions ouvertes seront fermées.' }}
      </p>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <label class="field">
        <span>Compte</span>
        <input id="email" name="email" type="email" autocomplete="username" :value="email" readonly placeholder="…" />
      </label>
      <label class="field">
        <span>Mot de passe</span>
        <input id="new-password" v-model="password" name="new-password" type="password" autocomplete="new-password" required autofocus />
      </label>
      <PasswordRules :password="password" />
      <label class="field">
        <span>Confirmez le mot de passe</span>
        <input id="confirm-password" v-model="confirm" name="confirm-password" type="password" autocomplete="new-password" required />
        <small v-if="mismatch" class="mismatch">Les deux mots de passe ne sont pas identiques.</small>
      </label>
      <button class="btn" type="submit" :disabled="busy || !password || password !== confirm">
        {{ busy ? 'Enregistrement…' : 'Enregistrer le mot de passe' }}
      </button>
    </template>
  </form>
</template>

<style scoped>
.mismatch { color: var(--danger) !important; }
</style>

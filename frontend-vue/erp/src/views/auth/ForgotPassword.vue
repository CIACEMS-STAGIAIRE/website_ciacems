<script setup lang="ts">
import { ref } from 'vue'
import { api, ApiError } from '../../api'
import './form.css'

const email = ref('')
const busy = ref(false)
const sent = ref('')
const error = ref('')

async function submit() {
  busy.value = true
  error.value = ''
  try {
    const r = await api<{ message: string }>('/auth/password/forgot', { body: { email: email.value } })
    sent.value = r.message
  } catch (e) {
    error.value = e instanceof ApiError ? e.message : 'Une erreur est survenue.'
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <form class="auth-form" novalidate @submit.prevent="submit">
    <h1>Mot de passe oublié</h1>
    <template v-if="!sent">
      <p class="lead">Indiquez votre adresse professionnelle. Vous recevrez un lien valable 30 minutes pour choisir un nouveau mot de passe.</p>
      <p v-if="error" class="notice error" role="alert">{{ error }}</p>
      <label class="field">
        <span>Adresse email</span>
        <input id="email" v-model.trim="email" name="email" type="email" autocomplete="username" placeholder="prenom.nom@ciacems.net" required autofocus />
      </label>
      <button class="btn" type="submit" :disabled="busy || !email">{{ busy ? 'Envoi…' : 'Envoyer le lien' }}</button>
    </template>
    <p v-else class="notice ok" role="status">{{ sent }} Pensez à regarder dans les courriers indésirables.</p>
    <div class="row"><RouterLink to="/connexion">Retour à la connexion</RouterLink></div>
  </form>
</template>

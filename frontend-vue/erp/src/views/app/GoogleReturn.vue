<script setup lang="ts">
// Retour de Google après « Connecter Google Drive ». Le cookie de session n'accompagne pas
// la redirection venue de Google : cette page renvoie le code à l'API par un appel ordinaire.
import { onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { api, ApiError } from '../../api'

const router = useRouter()

onMounted(async () => {
  const q = new URLSearchParams(window.location.search)
  const code = q.get('code')
  const state = q.get('state')
  let notice: { kind: 'ok' | 'error'; text: string }
  if (q.get('error') === 'access_denied') {
    notice = { kind: 'error', text: 'Connexion annulée.' }
  } else if (!code || !state) {
    notice = { kind: 'error', text: 'Réponse de Google incomplète : recommencez la connexion.' }
  } else {
    try {
      const r = await api<{ email: string }>('/admin/sauvegardes/google/retour', { body: { code, state } })
      notice = { kind: 'ok', text: `Google Drive connecté : ${r.email}` }
    } catch (e) {
      notice = { kind: 'error', text: e instanceof ApiError ? e.message : 'Une erreur est survenue.' }
    }
  }
  // Le code ne reste pas dans l'adresse ni dans l'historique.
  await router.replace({ path: '/sauvegardes', state: { notice } })
})
</script>

<template>
  <section><p class="empty">Connexion à Google Drive…</p></section>
</template>

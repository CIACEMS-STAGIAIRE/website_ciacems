<script setup lang="ts">
import Icon from './Icon.vue'
</script>

<template>
  <section class="dark rise d3">
    <div>
      <h2>Sécurité du compte</h2>
      <p>Connexion en deux étapes active</p>
    </div>
    <ul class="checks">
      <li><Icon name="lock" :size="18" /> Mot de passe personnel</li>
      <li><Icon name="mail" :size="18" /> Code envoyé par email à chaque connexion</li>
      <li><Icon name="clock" :size="18" /> Déconnexion après 2 h sans activité</li>
    </ul>
    <RouterLink to="/mon-compte" class="btn light">Changer mon mot de passe</RouterLink>
  </section>
</template>

<style scoped>
.checks { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
.checks li { display: flex; align-items: center; gap: 12px; font-size: 14px; color: #d6e4f0; }
.checks svg { color: var(--gold); flex: none; }
</style>

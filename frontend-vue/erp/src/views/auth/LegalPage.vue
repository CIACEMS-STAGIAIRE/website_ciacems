<script setup lang="ts">
// Pages publiques demandées par Google pour l'écran de consentement OAuth.
import './form.css'

defineProps<{ kind: 'confidentialite' | 'conditions' }>()
</script>

<template>
  <article class="auth-form legal">
    <template v-if="kind === 'confidentialite'">
      <h1>Règles de confidentialité</h1>
      <p class="lead">ERP CIACEMS est l'outil de gestion interne du cabinet CIACEMS (Abidjan). Il est réservé à son personnel.</p>
      <h2>Données traitées</h2>
      <p>L'ERP conserve les données de travail du cabinet : comptes du personnel, clients, projets, pointages, congés, ventes, dépenses et documents. Elles servent uniquement au fonctionnement du cabinet et ne sont ni vendues ni partagées avec des tiers.</p>
      <h2>Google Drive</h2>
      <p>L'ERP se connecte au compte Google Drive du cabinet, avec l'autorisation « drive.file ». Il y crée un dossier « Sauvegardes ERP » et y dépose chaque nuit une sauvegarde chiffrée de ses propres données. Il ne lit, ne modifie et ne supprime aucun autre fichier du Drive : il ne voit que les fichiers qu'il a lui-même créés.</p>
      <p>Les sauvegardes sont chiffrées avant l'envoi ; la clé qui permet de les relire est conservée par le cabinet, hors du serveur et hors du Drive. L'accès au Drive peut être retiré à tout moment depuis la page Sauvegardes de l'ERP ou depuis le compte Google.</p>
      <h2>Contact</h2>
      <p>Pour toute question sur ces données : la direction de CIACEMS, via <a href="https://ciacems.net/contact">ciacems.net/contact</a>.</p>
    </template>
    <template v-else>
      <h1>Conditions d'utilisation</h1>
      <p class="lead">ERP CIACEMS est l'outil de gestion interne du cabinet CIACEMS (Abidjan).</p>
      <h2>Accès</h2>
      <p>L'accès est réservé au personnel de CIACEMS. Les comptes sont créés par l'administrateur ; chacun est responsable de son mot de passe et des actions faites avec son compte, qui sont notées dans le journal.</p>
      <h2>Usage</h2>
      <p>L'ERP sert uniquement aux activités du cabinet. Les informations des clients et du personnel qu'il contient sont confidentielles et ne doivent pas être diffusées hors du cabinet.</p>
      <h2>Google Drive</h2>
      <p>La connexion au Google Drive du cabinet sert uniquement à y déposer les sauvegardes chiffrées de l'ERP. Seul un administrateur peut la mettre en place ou la retirer.</p>
      <h2>Contact</h2>
      <p>La direction de CIACEMS, via <a href="https://ciacems.net/contact">ciacems.net/contact</a>.</p>
    </template>
    <p><RouterLink to="/connexion">Retour à la connexion</RouterLink></p>
  </article>
</template>

<style scoped>
.legal h2 { font-size: 16px; font-weight: 650; margin: 18px 0 6px; }
.legal p { font-size: 14px; line-height: 1.6; margin: 0 0 8px; }
</style>

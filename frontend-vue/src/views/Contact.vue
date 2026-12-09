<script setup lang="ts">
import { reactive, ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import PageIntro from '../components/PageIntro.vue'
import ContactIcon from '../components/ContactIcon.vue'
import { contact } from '../content'
import { createMailto } from '../contact.mjs'
import { useReveal } from '../composables/useReveal'
import { contactApiConfigured, ContactSubmitError, submitContactMessage } from '../services/contact'

useReveal()
const route = useRoute()
const form = reactive({
  nom: '',
  organisation: '',
  email: '',
  sujet: typeof route.query.sujet === 'string' ? route.query.sujet : '',
  budget: '',
  message: '',
})
const consent = ref(false)
const status = ref<'sent' | 'prepared' | 'copy-error' | 'error' | ''>('')
const statusDetail = ref('')
const reference = ref('')
const sending = ref(false)
const copied = ref(false)
const apiEnabled = contactApiConfigured()
const mailto = computed(() => createMailto(form, contact.email, contact.emailSecondary))

async function submit() {
  if (!consent.value || sending.value) return
  status.value = ''
  statusDetail.value = ''
  reference.value = ''
  copied.value = false
  if (!apiEnabled) {
    window.location.href = mailto.value
    status.value = 'prepared'
    return
  }
  sending.value = true
  try {
    const result = await submitContactMessage(form, AbortSignal.timeout(15000))
    status.value = 'sent'
    statusDetail.value = result.message
    reference.value = result.reference
    form.nom = ''
    form.organisation = ''
    form.email = ''
    form.sujet = ''
    form.budget = ''
    form.message = ''
    consent.value = false
  } catch (error) {
    status.value = 'error'
    statusDetail.value =
      error instanceof ContactSubmitError
        ? error.message
        : error instanceof DOMException && error.name === 'TimeoutError'
          ? 'La requête a pris trop de temps. Réessayez ou contactez-nous par email.'
          : 'L’envoi n’a pas abouti.'
  } finally {
    sending.value = false
  }
}

async function copy() {
  try {
    await navigator.clipboard.writeText(decodeURIComponent(mailto.value.split('&body=')[1] || ''))
    copied.value = true
  } catch {
    copied.value = false
    status.value = 'copy-error'
  }
}
</script>
<template><PageIntro number="05" eyebrow="Nous saisir" title="Une mission commence" accent="par une conversation." description="Toute demande sérieuse mérite un cadrage sérieux. Décrivez votre contexte : nous vous répondons avec précision."/><section class="wrap section contact-grid"><aside class="contact-aside reveal"><p class="eyebrow">Un échange utile, dès le départ</p><h2>Parlons de votre<br><em>réalité.</em></h2><p>Votre organisation, vos contraintes, ce qui fonctionne et ce qui bloque. C’est là que notre travail commence.</p><ul class="contact-info contact-list"><li><span class="contact-badge"><ContactIcon name="email"/></span><div><small>Email</small><a :href="`mailto:${contact.email}`">{{contact.email}}</a><a v-if="contact.emailSecondary" class="contact-alt" :href="`mailto:${contact.emailSecondary}`">{{contact.emailSecondary}} <span class="contact-alt-label">(secours)</span></a></div></li><li><span class="contact-badge"><ContactIcon name="phone"/></span><div><small>Téléphone</small><a v-for="phone in contact.phones" :key="phone.tel" :href="phone.tel">{{phone.display}}</a></div></li><li><span class="contact-badge whatsapp"><ContactIcon name="whatsapp"/></span><div><small>WhatsApp</small><a :href="contact.whatsappUrl" target="_blank" rel="noopener">Écrire sur WhatsApp ↗<span class="sr-only"> (nouvel onglet)</span></a></div></li><li><span class="contact-badge"><ContactIcon name="location"/></span><div><small>Adresse</small><p class="contact-address"><template v-for="(line, i) in contact.addressLines" :key="line">{{line}}<br v-if="i < contact.addressLines.length - 1"></template><br>{{contact.location}}</p><a :href="contact.mapUrl" target="_blank" rel="noopener">Voir sur Google Maps ↗<span class="sr-only"> (nouvel onglet)</span></a></div></li></ul><div class="contact-note"><span aria-hidden="true">↗</span><p>Le cadrage approfondi est une prestation payante et documentée. Nous en définissons le périmètre avec vous.</p></div></aside><form class="contact-form reveal" @submit.prevent="submit"><div class="form-row"><label>Votre nom <span>*</span><input v-model.trim="form.nom" name="name" autocomplete="name" required maxlength="120" placeholder="Nom et prénom"></label><label>Votre organisation<input v-model.trim="form.organisation" name="organization" autocomplete="organization" maxlength="160" placeholder="Cabinet, entreprise, institution…"></label></div><label>Votre email <span>*</span><input v-model.trim="form.email" name="email" type="email" autocomplete="email" required maxlength="254" placeholder="vous@organisation.ci"></label><div class="form-row"><label>Votre besoin <span>*</span><input v-model.trim="form.sujet" name="subject" list="subjects" required maxlength="200" placeholder="Audit, développement, formation…"><datalist id="subjects"><option>Audit & Architecture SI</option><option>Ingénierie & Intégration</option><option>Formation & Accompagnement</option><option>Catalogue formations IA — établissements scolaires</option><option>Maintenance</option></datalist></label><label>Budget indicatif<select v-model="form.budget" name="budget"><option value="">À définir ensemble</option><option>100 000 à 300 000 FCFA</option><option>300 000 à 500 000 FCFA</option><option>500 000 à 1 500 000 FCFA</option><option>Plus de 1 500 000 FCFA</option></select></label></div><label>Votre contexte <span>*</span><textarea v-model.trim="form.message" name="message" required minlength="20" maxlength="5000" rows="6" placeholder="Quel problème cherchez-vous à résoudre ? Quels outils utilisez-vous aujourd’hui ? Quelles sont vos contraintes ?"></textarea></label><label class="checkbox-label"><input v-model="consent" type="checkbox" required><span>J’accepte que ces informations soient utilisées par CIACEMS pour répondre à ma demande.</span></label><p class="form-hint">{{apiEnabled?'Vos informations sont transmises à CIACEMS pour traiter votre demande.':'Ce formulaire prépare un email dans votre messagerie. Vous pourrez le relire et l’envoyer vous-même.'}}</p><button class="button gold" type="submit" :disabled="sending">{{sending?'Envoi en cours…':apiEnabled?'Envoyer ma demande':'Préparer mon email'}} <span>↗</span></button><div v-if="status" class="form-status" role="status"><template v-if="status==='sent'"><p>{{statusDetail || 'Votre demande a bien été transmise à CIACEMS.'}}</p><p v-if="reference" class="mono">Réf. {{ reference }}</p></template><template v-else-if="status==='prepared'">Votre email est préparé. Finalisez l’envoi dans votre messagerie. Si elle ne s’est pas ouverte, <a :href="mailto">ouvrez-la ici</a> ou copiez votre demande.</template><template v-else-if="status==='copy-error'">La copie automatique n’est pas disponible. Vous pouvez envoyer votre message à {{contact.email}}.</template><template v-else><p>{{statusDetail || 'L’envoi n’a pas abouti.'}}</p><p>Votre texte est conservé. Réessayez ou <a :href="mailto">envoyez votre demande par email</a>.</p></template><button v-if="status!=='sent'" type="button" class="text-link" @click="copy">{{copied?'Demande copiée ✓':'Copier ma demande'}}</button></div></form></section><section class="wrap contact-map" aria-labelledby="map-title"><div class="contact-map-head"><h2 id="map-title">Nous trouver</h2><p class="contact-address"><template v-for="(line, i) in contact.addressLines" :key="line">{{line}}<br v-if="i < contact.addressLines.length - 1"></template><br>{{contact.location}}</p><a :href="contact.mapUrl" class="text-link" target="_blank" rel="noopener">Itinéraire sur Google Maps <span aria-hidden="true">↗</span><span class="sr-only">(nouvel onglet)</span></a></div><iframe :src="contact.mapEmbed" title="Carte Google Maps : CIACEMS, Immeuble Bleuet I09, Cité Ève / CNPS, Cocody Angré, Abidjan" loading="lazy" referrerpolicy="no-referrer-when-downgrade" allowfullscreen></iframe></section></template>

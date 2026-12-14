<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api, ApiError, type User } from '../../api'
import { rememberPassword } from '../../credentials'
import { homeFor, setUser } from '../../session'
import './form.css'

const router = useRouter()
const route = useRoute()

const step = ref<'password' | 'code'>('password')
const email = ref('')
const password = ref('')
const code = ref('')
const maskedEmail = ref('')
const error = ref('')
const info = ref('')
const busy = ref(false)
const cooldown = ref(0)
const codeInput = ref<HTMLInputElement>()
let tick: number | undefined

function startCooldown(seconds: number) {
  cooldown.value = seconds
  window.clearInterval(tick)
  tick = window.setInterval(() => {
    cooldown.value = Math.max(0, cooldown.value - 1)
    if (!cooldown.value) window.clearInterval(tick)
  }, 1000)
}
onBeforeUnmount(() => window.clearInterval(tick))

function message(e: unknown) {
  return e instanceof ApiError ? e.message : 'Une erreur est survenue.'
}

async function submitPassword() {
  error.value = ''
  busy.value = true
  try {
    const r = await api<{ email: string }>('/auth/login', { body: { email: email.value, password: password.value } })
    maskedEmail.value = r.email
    // Mot de passe accepté : on propose de l'enregistrer avant de passer à l'étape du code.
    void rememberPassword(email.value, password.value)
    password.value = ''
    step.value = 'code'
    startCooldown(60)
    busy.value = false
    await nextTick()
    codeInput.value?.focus()
  } catch (e) {
    error.value = message(e)
  } finally {
    busy.value = false
  }
}

const digits = computed(() => Array.from({ length: 6 }, (_, i) => code.value[i] ?? ''))

function onCodeInput(e: Event) {
  code.value = (e.target as HTMLInputElement).value.replace(/\D/g, '').slice(0, 6)
  if (code.value.length === 6) submitCode()
}

async function submitCode() {
  if (busy.value || code.value.length !== 6) return
  error.value = ''
  info.value = ''
  busy.value = true
  try {
    const r = await api<{ user: User }>('/auth/code', { body: { code: code.value } })
    setUser(r.user)
    const next = typeof route.query.suite === 'string' && /^\/(?!\/)/.test(route.query.suite) ? route.query.suite : homeFor(r.user.role)
    await router.replace(next)
  } catch (e) {
    code.value = ''
    if (e instanceof ApiError && e.status === 401) {
      backToPassword(e.message)
    } else {
      error.value = message(e)
      busy.value = false
      await nextTick()
      codeInput.value?.focus()
    }
  } finally {
    busy.value = false
  }
}

async function resend() {
  error.value = ''
  info.value = ''
  try {
    await api('/auth/code/resend', { method: 'POST' })
    info.value = 'Un nouveau code vient de partir. Le précédent ne fonctionne plus.'
    startCooldown(60)
  } catch (e) {
    if (e instanceof ApiError && e.status === 401) return backToPassword(e.message)
    if (e instanceof ApiError && e.retryAfter) startCooldown(Math.min(e.retryAfter, 600))
    error.value = message(e)
  }
}

function backToPassword(reason = '') {
  step.value = 'password'
  code.value = ''
  error.value = reason
  info.value = ''
}
</script>

<template>
  <form v-if="step === 'password'" id="connexion" class="auth-form" method="post" action="/connexion" novalidate @submit.prevent="submitPassword">
    <span class="step" aria-hidden="true"><i class="on" /><i /> Étape 1 sur 2</span>
    <h1>Bon retour parmi nous</h1>
    <p class="lead">Connectez-vous avec votre adresse email professionnelle.</p>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <label class="field">
      <span>Adresse email</span>
      <input id="email" v-model.trim="email" name="email" type="email" autocomplete="username" placeholder="prenom.nom@ciacems.net" required autofocus />
    </label>
    <label class="field">
      <span>Mot de passe</span>
      <input id="password" v-model="password" name="password" type="password" autocomplete="current-password" required />
    </label>
    <div class="row">
      <RouterLink to="/mot-de-passe-oublie">Mot de passe oublié&nbsp;?</RouterLink>
    </div>
    <button class="btn" type="submit" :disabled="busy || !email || !password">
      {{ busy ? 'Vérification…' : 'Continuer' }}
    </button>
  </form>

  <form v-else class="auth-form" novalidate @submit.prevent="submitCode">
    <span class="step" aria-hidden="true"><i class="on" /><i class="on" /> Étape 2 sur 2</span>
    <h1>Vérifiez vos emails</h1>
    <p class="lead">Saisissez le code à 6 chiffres envoyé à <strong>{{ maskedEmail }}</strong>. Il expire dans 10 minutes.</p>
    <p v-if="error" class="notice error" role="alert">{{ error }}</p>
    <p v-if="info" class="notice info" role="status">{{ info }}</p>
    <label class="code" :class="{ busy }">
      <span class="sr">Code à 6 chiffres</span>
      <input
        ref="codeInput"
        name="code"
        :value="code"
        inputmode="numeric"
        autocomplete="one-time-code"
        maxlength="6"
        :disabled="busy"
        @input="onCodeInput"
      />
      <span v-for="(d, i) in digits" :key="i" class="cell" :class="{ filled: d, current: i === code.length }" aria-hidden="true">{{ d }}</span>
    </label>
    <button class="btn" type="submit" :disabled="busy || code.length !== 6">{{ busy ? 'Connexion…' : 'Se connecter' }}</button>
    <div class="row">
      <button type="button" class="link-btn" :disabled="cooldown > 0" @click="resend">
        {{ cooldown > 0 ? `Renvoyer le code dans ${cooldown} s` : 'Renvoyer le code' }}
      </button>
      <button type="button" class="link-btn" @click="backToPassword()">Changer de compte</button>
    </div>
  </form>
</template>

<style scoped>
.code { position: relative; display: grid; grid-template-columns: repeat(6, 1fr); gap: 10px; cursor: text; }
.code input { position: absolute; inset: 0; opacity: 0; width: 100%; font-size: 16px; cursor: text; }
.cell {
  height: 68px; display: grid; place-items: center; font-family: var(--mono); font-size: 28px; font-weight: 500;
  background: var(--tile); border: 1.5px solid transparent; border-radius: 18px;
  transition: background .2s, border-color .2s, transform .2s var(--ease), color .2s;
}
.cell.filled { background: var(--night); color: #fff; }
.code:focus-within .cell.current { background: var(--surface); border-color: var(--night); transform: translateY(-3px); box-shadow: 0 0 0 4px rgba(44, 133, 198, .16); }
.code.busy .cell { opacity: .6; }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
</style>

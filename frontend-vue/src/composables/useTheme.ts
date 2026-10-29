import { computed, onMounted, onUnmounted, ref } from 'vue'

export type ThemePreference = 'system' | 'light' | 'dark'
const KEY = 'ciacems-theme'

export function getThemePreference(): ThemePreference {
  const v = localStorage.getItem(KEY)
  return v === 'light' || v === 'dark' || v === 'system' ? v : 'system'
}

export function resolveTheme(pref = getThemePreference()): 'light' | 'dark' {
  if (pref === 'light') return 'light'
  if (pref === 'dark') return 'dark'
  return window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark'
}

function syncMeta(resolved: 'light' | 'dark', pref: ThemePreference = getThemePreference()) {
  document.documentElement.style.colorScheme = resolved
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', resolved === 'light' ? '#f4f7fb' : '#111318')
  document.querySelector('meta[name="color-scheme"]')?.setAttribute(
    'content',
    pref === 'system' ? 'dark light' : resolved === 'light' ? 'light' : 'dark',
  )
  window.dispatchEvent(new CustomEvent('ciacems-theme-change', { detail: resolved }))
}

export function applyThemePreference(pref: ThemePreference) {
  const root = document.documentElement
  if (pref === 'system') delete root.dataset.theme
  else root.dataset.theme = pref
  localStorage.setItem(KEY, pref)
  syncMeta(resolveTheme(pref), pref)
}

export function cycleThemePreference(): ThemePreference {
  const order: ThemePreference[] = ['system', 'light', 'dark']
  const next = order[(order.indexOf(getThemePreference()) + 1) % order.length]
  applyThemePreference(next)
  return next
}

const pref = ref<ThemePreference>('system')
const resolved = ref<'light' | 'dark'>('dark')

export function useTheme() {
  const refresh = () => {
    pref.value = getThemePreference()
    resolved.value = resolveTheme(pref.value)
    syncMeta(resolved.value, pref.value)
  }

  let mq: MediaQueryList | undefined
  const onSystem = () => {
    if (getThemePreference() !== 'system') return
    pref.value = 'system'
    resolved.value = resolveTheme('system')
    syncMeta(resolved.value, 'system')
  }

  onMounted(() => {
    applyThemePreference(getThemePreference())
    pref.value = getThemePreference()
    resolved.value = resolveTheme(pref.value)
    mq = window.matchMedia('(prefers-color-scheme: light)')
    mq.addEventListener('change', onSystem)
  })
  onUnmounted(() => mq?.removeEventListener('change', onSystem))

  const label = computed(() => {
    if (pref.value === 'system') return `Thème automatique (${resolved.value === 'light' ? 'clair' : 'sombre'})`
    return pref.value === 'light' ? 'Thème clair' : 'Thème sombre'
  })

  const cycle = () => {
    const next = cycleThemePreference()
    pref.value = next
    resolved.value = resolveTheme(next)
    return next
  }

  return { preference: pref, resolved, label, cycle, apply: applyThemePreference }
}

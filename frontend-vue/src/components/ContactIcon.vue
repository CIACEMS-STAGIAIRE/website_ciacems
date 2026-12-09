<script setup lang="ts">
defineProps<{ name: 'email' | 'phone' | 'whatsapp' | 'location' }>()
</script>

<template>
  <svg class="contact-icon" viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
    <template v-if="name === 'email'">
      <rect x="3" y="5" width="18" height="14" rx="2" />
      <path d="m3.5 6.5 8.5 6.5 8.5-6.5" />
    </template>
    <path v-else-if="name === 'phone'" d="M6.6 3.5h-2a1.5 1.5 0 0 0-1.5 1.6C3.6 13.3 10.7 20.4 18.9 20.9a1.5 1.5 0 0 0 1.6-1.5v-2a1.5 1.5 0 0 0-1.1-1.4l-3-.9a1.5 1.5 0 0 0-1.6.5l-.9 1.1a12 12 0 0 1-5.6-5.6l1.1-.9a1.5 1.5 0 0 0 .5-1.6l-.9-3a1.5 1.5 0 0 0-1.4-1.1Z" />
    <template v-else-if="name === 'whatsapp'">
      <path d="M12 3a9 9 0 0 0-7.8 13.5L3 21l4.6-1.2A9 9 0 1 0 12 3Z" />
      <path d="M9.1 7.8c-.3 0-.7.1-.9.4-.4.4-.8 1-.8 1.9 0 1.6 1.2 3.2 2.9 4.6 1.6 1.3 3.2 1.9 4.4 1.9.9 0 1.5-.5 1.8-1 .2-.3.2-.7.1-.9l-1.8-.9c-.2-.1-.5 0-.6.2l-.6.7c-.1.1-.3.2-.5.1-1-.4-2.2-1.4-2.7-2.4-.1-.2 0-.4.1-.5l.5-.6c.1-.2.2-.4.1-.6l-.8-1.9c-.1-.2-.2-.3-.4-.3Z" fill="currentColor" stroke="none" />
    </template>
    <template v-else>
      <path d="M12 21s-6.5-5.6-6.5-11a6.5 6.5 0 0 1 13 0c0 5.4-6.5 11-6.5 11Z" />
      <circle cx="12" cy="10" r="2.4" />
    </template>
  </svg>
</template>

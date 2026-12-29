<script setup lang="ts">
import AppIcon from "./AppIcon.vue";
withDefaults(defineProps<{ title: string; message: string; confirmText?: string; danger?: boolean }>(), { confirmText: "确认", danger: false });
const emit = defineEmits<{ close: []; confirm: [] }>();
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="emit('close')">
    <div class="modal-card confirm-modal" role="alertdialog">
      <div class="confirm-icon" :class="{ danger }"><AppIcon :name="danger ? 'trash' : 'info'" :size="23" /></div>
      <h3>{{ title }}</h3>
      <p>{{ message }}</p>
      <div class="modal-footer"><button class="secondary-button" @click="emit('close')">取消</button><button class="primary-button" :class="{ 'danger-button': danger }" @click="emit('confirm')">{{ confirmText }}</button></div>
    </div>
  </div>
</template>

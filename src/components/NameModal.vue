<script setup lang="ts">
import { nextTick, ref } from "vue";
import AppIcon from "./AppIcon.vue";

const props = defineProps<{ title: string; initialValue?: string; confirmText?: string }>();
const emit = defineEmits<{ close: []; confirm: [name: string] }>();
const name = ref(props.initialValue || "");
const input = ref<HTMLInputElement | null>(null);
nextTick(() => { input.value?.focus(); input.value?.select(); });
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="emit('close')">
    <form class="modal-card compact-modal" @submit.prevent="name.trim() && emit('confirm', name.trim())">
      <div class="modal-header"><h3>{{ title }}</h3><button type="button" class="icon-button" @click="emit('close')"><AppIcon name="close" :size="18" /></button></div>
      <div class="modal-body">
        <label class="field-label">集合名称<input ref="input" v-model="name" placeholder="例如：用户服务" maxlength="80" /></label>
      </div>
      <div class="modal-footer"><button type="button" class="secondary-button" @click="emit('close')">取消</button><button class="primary-button" :disabled="!name.trim()">{{ confirmText || '保存' }}</button></div>
    </form>
  </div>
</template>

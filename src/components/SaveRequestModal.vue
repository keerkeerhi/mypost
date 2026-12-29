<script setup lang="ts">
import { nextTick, ref } from "vue";
import type { Collection, RequestData } from "../types";
import AppIcon from "./AppIcon.vue";

const props = defineProps<{ request: RequestData; collections: Collection[] }>();
const emit = defineEmits<{ close: []; save: [name: string, collectionId: string, newCollectionName: string] }>();
const name = ref(props.request.name === "新建请求" ? "" : props.request.name);
const collectionId = ref(props.request.collectionId || props.collections[0]?.id || "__new");
const newCollectionName = ref("");
const input = ref<HTMLInputElement | null>(null);
nextTick(() => input.value?.focus());

function submit(): void {
  if (!name.value.trim()) return;
  if (collectionId.value === "__new" && !newCollectionName.value.trim()) return;
  emit("save", name.value.trim(), collectionId.value === "__new" ? "" : collectionId.value, newCollectionName.value.trim());
}
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="emit('close')">
    <form class="modal-card save-modal" @submit.prevent="submit">
      <div class="modal-header"><h3>保存请求</h3><button type="button" class="icon-button" @click="emit('close')"><AppIcon name="close" :size="18" /></button></div>
      <div class="modal-body form-stack">
        <label class="field-label">请求名称<input ref="input" v-model="name" placeholder="给这个请求起个名字" /></label>
        <label class="field-label">保存到集合
          <select v-model="collectionId">
            <option v-for="collection in collections" :key="collection.id" :value="collection.id">{{ collection.name }}</option>
            <option value="__new">＋ 新建集合</option>
          </select>
        </label>
        <label v-if="collectionId === '__new'" class="field-label">新集合名称<input v-model="newCollectionName" placeholder="例如：订单服务" /></label>
      </div>
      <div class="modal-footer"><button type="button" class="secondary-button" @click="emit('close')">取消</button><button class="primary-button" :disabled="!name.trim() || (collectionId === '__new' && !newCollectionName.trim())"><AppIcon name="save" :size="15" /> 保存请求</button></div>
    </form>
  </div>
</template>

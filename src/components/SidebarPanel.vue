<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { Collection, HistoryItem, RequestData } from "../types";
import { formatDate, formatDuration } from "../utils";
import AppIcon from "./AppIcon.vue";

const props = defineProps<{
  collections: Collection[];
  history: HistoryItem[];
  section: "collections" | "history";
  selectedRequestId: string;
}>();
const emit = defineEmits<{
  "update:section": [value: "collections" | "history"];
  "open-request": [request: RequestData];
  "new-request": [collectionId: string];
  "new-collection": [];
  "edit-collection": [collection: Collection];
  "delete-collection": [collection: Collection];
  "delete-request": [request: RequestData];
  "open-history": [item: HistoryItem];
  "delete-history": [id: string];
  "clear-history": [];
  settings: [];
}>();

const search = ref("");
const expanded = ref<Set<string>>(new Set());
watch(() => props.collections, (collections) => {
  collections.forEach((collection) => {
    if (!expanded.value.has(collection.id)) expanded.value.add(collection.id);
  });
}, { immediate: true, deep: false });

const filteredCollections = computed(() => {
  const query = search.value.trim().toLowerCase();
  if (!query) return props.collections;
  return props.collections.map((collection) => ({
    ...collection,
    requests: collection.requests.filter((request) => `${request.name} ${request.url} ${request.method}`.toLowerCase().includes(query)),
  })).filter((collection) => collection.name.toLowerCase().includes(query) || collection.requests.length);
});
const filteredHistory = computed(() => {
  const query = search.value.trim().toLowerCase();
  if (!query) return props.history;
  return props.history.filter((item) => `${item.requestName} ${item.url} ${item.method}`.toLowerCase().includes(query));
});

function toggle(id: string): void {
  if (expanded.value.has(id)) expanded.value.delete(id);
  else expanded.value.add(id);
  expanded.value = new Set(expanded.value);
}
</script>

<template>
  <aside class="navigation-rail">
    <div class="brand-mark" title="Mypost"><AppIcon name="logo" :size="25" /></div>
    <div class="rail-nav">
      <button :class="{ active: section === 'collections' }" title="集合" @click="emit('update:section', 'collections')"><AppIcon name="collection" :size="20" /><span>集合</span></button>
      <button :class="{ active: section === 'history' }" title="历史记录" @click="emit('update:section', 'history')"><AppIcon name="history" :size="20" /><span>历史</span></button>
    </div>
    <button class="rail-settings" title="设置" @click="emit('settings')"><AppIcon name="settings" :size="20" /></button>
  </aside>

  <aside class="sidebar-panel">
    <div class="sidebar-title">
      <h2>{{ section === 'collections' ? '集合' : '历史记录' }}</h2>
      <button v-if="section === 'collections'" class="icon-button" title="新建集合" @click="emit('new-collection')"><AppIcon name="plus" :size="18" /></button>
      <button v-else-if="history.length" class="text-icon-button" title="清空历史" @click="emit('clear-history')">清空</button>
    </div>
    <label class="sidebar-search">
      <AppIcon name="search" :size="15" />
      <input v-model="search" :placeholder="section === 'collections' ? '搜索请求' : '搜索历史记录'" />
      <button v-if="search" @click="search = ''"><AppIcon name="close" :size="12" /></button>
    </label>

    <div v-if="section === 'collections'" class="sidebar-scroll">
      <div v-for="collection in filteredCollections" :key="collection.id" class="collection-group">
        <div class="collection-row">
          <button class="collection-main" @click="toggle(collection.id)">
            <AppIcon name="chevron" :size="12" :class="{ rotated: expanded.has(collection.id) }" class="collection-chevron" />
            <span>{{ collection.name }}</span>
            <small>{{ collection.requests.length }}</small>
          </button>
          <div class="collection-actions">
            <button title="新建请求" @click="emit('new-request', collection.id)"><AppIcon name="plus" :size="14" /></button>
            <button title="重命名集合" @click="emit('edit-collection', collection)"><AppIcon name="edit" :size="13" /></button>
            <button title="删除集合" @click="emit('delete-collection', collection)"><AppIcon name="trash" :size="13" /></button>
          </div>
        </div>
        <div v-if="expanded.has(collection.id)" class="request-tree">
          <div v-for="request in collection.requests" :key="request.id" class="request-tree-row" :class="{ selected: selectedRequestId === request.id }">
            <button class="request-tree-main" @click="emit('open-request', request)">
              <span class="method-mini" :class="request.method.toLowerCase()">{{ request.method === 'DELETE' ? 'DEL' : request.method === 'OPTIONS' ? 'OPT' : request.method }}</span>
              <span>{{ request.name }}</span>
            </button>
            <button class="request-delete" title="删除请求" @click="emit('delete-request', request)"><AppIcon name="trash" :size="12" /></button>
          </div>
          <div v-if="!collection.requests.length" class="empty-collection">此集合还没有请求</div>
        </div>
      </div>
      <div v-if="!filteredCollections.length" class="sidebar-empty">
        <AppIcon :name="search ? 'search' : 'collection'" :size="28" />
        <strong>{{ search ? '没有匹配的请求' : '从第一个集合开始' }}</strong>
        <span>{{ search ? '试试其他关键词' : '用集合整理你的 API 请求' }}</span>
        <button v-if="!search" class="secondary-button" @click="emit('new-collection')"><AppIcon name="plus" :size="14" /> 新建集合</button>
      </div>
    </div>

    <div v-else class="sidebar-scroll history-list">
      <div v-for="item in filteredHistory" :key="item.id" class="history-row">
        <button class="history-main" @click="emit('open-history', item)">
          <span class="history-line">
            <span class="method-mini" :class="item.method.toLowerCase()">{{ item.method === 'DELETE' ? 'DEL' : item.method }}</span>
            <strong>{{ item.requestName }}</strong>
            <time>{{ formatDate(item.createdAt) }}</time>
          </span>
          <span class="history-url">{{ item.url }}</span>
          <span class="history-stats">
            <span :class="item.status && item.status < 400 ? 'history-success' : 'history-failure'">{{ item.status || 'ERR' }}</span>
            <span>{{ formatDuration(item.durationMs) }}</span>
          </span>
        </button>
        <button class="history-delete" title="删除这条记录" @click="emit('delete-history', item.id)"><AppIcon name="close" :size="13" /></button>
      </div>
      <div v-if="!filteredHistory.length" class="sidebar-empty">
        <AppIcon name="history" :size="28" />
        <strong>{{ search ? '没有匹配的记录' : '还没有请求历史' }}</strong>
        <span>{{ search ? '试试其他关键词' : '发送请求后会自动记录在这里' }}</span>
      </div>
    </div>
    <div class="local-storage-note"><span class="local-dot"></span> 数据仅保存在此设备</div>
  </aside>
</template>

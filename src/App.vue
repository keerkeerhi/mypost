<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import {
  clearHistory,
  deleteCollection,
  deleteHistory,
  deleteRequest,
  loadSnapshot,
  recordHistory,
  saveCollection,
  saveRequest,
  setActiveEnvironment,
} from "./data";
import { sendRequest } from "./http";
import type { Collection, Environment, HistoryItem, RequestData, RequestSettings, RequestTab, Snapshot } from "./types";
import { clone, createRequest, snapshotRequest, uid } from "./utils";
import AppIcon from "./components/AppIcon.vue";
import ConfirmDialog from "./components/ConfirmDialog.vue";
import EnvironmentModal from "./components/EnvironmentModal.vue";
import NameModal from "./components/NameModal.vue";
import RequestEditor from "./components/RequestEditor.vue";
import ResponsePanel from "./components/ResponsePanel.vue";
import SaveRequestModal from "./components/SaveRequestModal.vue";
import SettingsModal from "./components/SettingsModal.vue";
import SidebarPanel from "./components/SidebarPanel.vue";

const loading = ref(true);
const loadError = ref("");
const section = ref<"collections" | "history">("collections");
const collections = ref<Collection[]>([]);
const environments = ref<Environment[]>([]);
const history = ref<HistoryItem[]>([]);
const activeEnvironmentId = ref("");
const tabs = ref<RequestTab[]>([]);
const activeTabId = ref("");
const showEnvironment = ref(false);
const showSettings = ref(false);
const showSaveRequest = ref(false);
const collectionModal = ref<{ id: string | null; name: string } | null>(null);
const toast = ref("");
const confirmState = ref<{
  title: string;
  message: string;
  confirmText: string;
  danger: boolean;
  action: () => void | Promise<void>;
} | null>(null);
const settings = ref<RequestSettings>(loadSettings());

function loadSettings(): RequestSettings {
  try {
    const value = JSON.parse(localStorage.getItem("mypost-settings") || "{}");
    return { timeoutMs: Number(value.timeoutMs) || 30000, verifyTls: value.verifyTls !== false };
  } catch { return { timeoutMs: 30000, verifyTls: true }; }
}

const currentTab = computed(() => tabs.value.find((tab) => tab.request.id === activeTabId.value) || null);
const activeRequest = computed<RequestData>({
  get: () => currentTab.value!.request,
  set: (request) => { if (currentTab.value) currentTab.value.request = request; },
});
const activeResponse = computed(() => currentTab.value?.response || null);
const activeError = computed(() => currentTab.value?.error || "");
const activeSending = computed(() => currentTab.value?.sending || false);
const activeEnvironment = computed(() => environments.value.find((item) => item.id === activeEnvironmentId.value));
const currentCollectionName = computed(() => collections.value.find((item) => item.id === currentTab.value?.request.collectionId)?.name || "");
const isDirty = computed(() => currentTab.value ? currentTab.value.savedSnapshot !== snapshotRequest(currentTab.value.request) : false);

function applySnapshot(snapshot: Snapshot): void {
  collections.value = snapshot.collections;
  environments.value = snapshot.environments;
  activeEnvironmentId.value = snapshot.activeEnvironmentId;
  history.value = snapshot.history;
}

async function refresh(): Promise<void> {
  applySnapshot(await loadSnapshot());
}

function notify(message: string): void {
  toast.value = message;
  window.setTimeout(() => { if (toast.value === message) toast.value = ""; }, 2400);
}

function openRequest(request: RequestData): void {
  const existing = tabs.value.find((tab) => tab.request.id === request.id);
  if (existing) { activeTabId.value = request.id; return; }
  const copy = clone(request);
  tabs.value.push({ request: copy, response: null, error: "", sending: false, savedSnapshot: snapshotRequest(copy) });
  activeTabId.value = copy.id;
}

function newRequest(collectionId = ""): void {
  const request = createRequest(collectionId || currentTab.value?.request.collectionId || collections.value[0]?.id || "");
  tabs.value.push({ request, response: null, error: "", sending: false, savedSnapshot: "" });
  activeTabId.value = request.id;
  section.value = "collections";
}

function closeTabNow(id: string): void {
  const index = tabs.value.findIndex((tab) => tab.request.id === id);
  if (index < 0) return;
  tabs.value.splice(index, 1);
  if (activeTabId.value === id) activeTabId.value = tabs.value[Math.min(index, tabs.value.length - 1)]?.request.id || "";
}

function closeTab(id: string): void {
  const tab = tabs.value.find((item) => item.request.id === id);
  if (!tab) return;
  if (tab.savedSnapshot !== snapshotRequest(tab.request)) {
    confirmState.value = {
      title: "关闭未保存的请求？",
      message: `“${tab.request.name}”有尚未保存的修改，关闭后这些修改将丢失。`,
      confirmText: "仍要关闭",
      danger: true,
      action: () => closeTabNow(id),
    };
  } else closeTabNow(id);
}

function askDeleteRequest(request: RequestData): void {
  confirmState.value = {
    title: "删除请求？",
    message: `将永久删除“${request.name}”，此操作无法撤销。`,
    confirmText: "删除",
    danger: true,
    action: async () => {
      await deleteRequest(request.id);
      closeTabNow(request.id);
      await refresh();
      notify("请求已删除");
    },
  };
}

function askDeleteCollection(collection: Collection): void {
  confirmState.value = {
    title: "删除集合？",
    message: `“${collection.name}”中的 ${collection.requests.length} 个请求也会一并删除。`,
    confirmText: "删除集合",
    danger: true,
    action: async () => {
      await deleteCollection(collection.id);
      tabs.value.filter((tab) => tab.request.collectionId === collection.id).forEach((tab) => closeTabNow(tab.request.id));
      await refresh();
      notify("集合已删除");
    },
  };
}

async function submitCollection(name: string): Promise<void> {
  if (!collectionModal.value) return;
  await saveCollection(collectionModal.value.id, name);
  collectionModal.value = null;
  await refresh();
  notify("集合已保存");
}

function saveCurrent(): void {
  if (!currentTab.value || currentTab.value.sending) return;
  const request = currentTab.value.request;
  if (!request.name.trim()) { notify("请先输入请求名称"); return; }
  const saved = collections.value.some((collection) => collection.requests.some((item) => item.id === request.id));
  if (saved && request.collectionId) persistRequest(request.name, request.collectionId, "");
  else showSaveRequest.value = true;
}

async function persistRequest(name: string, collectionId: string, newCollectionName: string): Promise<void> {
  if (!currentTab.value) return;
  try {
    let targetCollection = collectionId;
    if (!targetCollection && newCollectionName) targetCollection = await saveCollection(null, newCollectionName);
    if (!targetCollection) throw new Error("请选择集合");
    currentTab.value.request.name = name;
    currentTab.value.request.collectionId = targetCollection;
    await saveRequest(currentTab.value.request);
    currentTab.value.savedSnapshot = snapshotRequest(currentTab.value.request);
    showSaveRequest.value = false;
    await refresh();
    notify("请求已保存");
  } catch (reason) { notify(String(reason)); }
}

async function sendCurrent(): Promise<void> {
  const tab = currentTab.value;
  if (!tab || tab.sending || !tab.request.url.trim()) return;
  tab.sending = true;
  tab.error = "";
  let resolved: RequestData = clone(tab.request);
  let duration = 0;
  try {
    const result = await sendRequest(tab.request, activeEnvironment.value, settings.value);
    resolved = result.request;
    tab.response = result.response;
    duration = result.response.durationMs;
    await recordHistory({
      id: uid("history"),
      requestName: tab.request.name,
      method: tab.request.method,
      url: result.request.url,
      status: result.response.status,
      statusText: result.response.statusText,
      durationMs: result.response.durationMs,
      size: result.response.size,
      request: clone(tab.request),
      createdAt: new Date().toISOString(),
    });
  } catch (reason) {
    const message = String(reason);
    tab.error = message;
    tab.response = null;
    try {
      await recordHistory({
        id: uid("history"), requestName: tab.request.name, method: tab.request.method, url: resolved.url,
        status: null, statusText: message, durationMs: duration, size: 0, request: clone(tab.request), createdAt: new Date().toISOString(),
      });
    } catch { /* preserve the original request error */ }
  } finally {
    tab.sending = false;
    try { history.value = (await loadSnapshot()).history; } catch { /* history refresh is non-blocking */ }
  }
}

function openHistory(item: HistoryItem): void {
  const request = clone(item.request);
  request.id = uid("request");
  request.collectionId = collections.value.some((collection) => collection.id === request.collectionId) ? request.collectionId : "";
  tabs.value.push({ request, response: null, error: "", sending: false, savedSnapshot: "" });
  activeTabId.value = request.id;
}

async function changeEnvironment(event: Event): Promise<void> {
  const id = (event.target as HTMLSelectElement).value;
  const previous = activeEnvironmentId.value;
  activeEnvironmentId.value = id;
  try { await setActiveEnvironment(id); } catch (reason) { activeEnvironmentId.value = previous; notify(String(reason)); }
}

async function runConfirm(): Promise<void> {
  const state = confirmState.value;
  if (!state) return;
  confirmState.value = null;
  try { await state.action(); } catch (reason) { notify(String(reason)); }
}

function saveSettings(value: RequestSettings): void {
  settings.value = { timeoutMs: Math.min(300000, Math.max(1000, Number(value.timeoutMs) || 30000)), verifyTls: value.verifyTls };
  localStorage.setItem("mypost-settings", JSON.stringify(settings.value));
  showSettings.value = false;
  notify("设置已保存");
}

function handleKeyboard(event: KeyboardEvent): void {
  if (!(event.metaKey || event.ctrlKey)) return;
  if (event.key === "Enter") { event.preventDefault(); sendCurrent(); }
  if (event.key.toLowerCase() === "s") { event.preventDefault(); saveCurrent(); }
}

onMounted(async () => {
  window.addEventListener("keydown", handleKeyboard);
  try {
    await refresh();
    const first = collections.value[0]?.requests[0];
    if (first) openRequest(first);
  } catch (reason) { loadError.value = String(reason); } finally { loading.value = false; }
});
onUnmounted(() => window.removeEventListener("keydown", handleKeyboard));
</script>

<template>
  <div class="app-shell">
    <div v-if="loading" class="app-loading"><div class="brand-mark large"><AppIcon name="logo" :size="30" /></div><span>正在打开工作区…</span></div>
    <div v-else-if="loadError" class="app-loading"><AppIcon name="info" :size="30" /><strong>工作区加载失败</strong><p>{{ loadError }}</p><button class="primary-button" @click="refresh().then(() => loadError = '')">重试</button></div>
    <template v-else>
      <header class="app-header">
        <div class="workspace-title"><span>我的工作区</span><i></i><span>本地</span></div>
        <div class="environment-picker">
          <AppIcon name="environment" :size="15" />
          <select :value="activeEnvironmentId" title="选择环境" @change="changeEnvironment">
            <option value="">无环境</option>
            <option v-for="environment in environments" :key="environment.id" :value="environment.id">{{ environment.name }}</option>
          </select>
          <AppIcon name="chevron" :size="10" />
          <button @click="showEnvironment = true">管理环境</button>
        </div>
      </header>
      <div class="app-body">
        <SidebarPanel
          v-model:section="section"
          :collections="collections"
          :history="history"
          :selected-request-id="activeTabId"
          @open-request="openRequest"
          @new-request="newRequest"
          @new-collection="collectionModal = { id: null, name: '' }"
          @edit-collection="collectionModal = { id: $event.id, name: $event.name }"
          @delete-collection="askDeleteCollection"
          @delete-request="askDeleteRequest"
          @open-history="openHistory"
          @delete-history="deleteHistory($event).then(refresh)"
          @clear-history="clearHistory().then(refresh)"
          @settings="showSettings = true"
        />

        <main class="main-workspace">
          <div class="request-tabbar">
            <div class="request-tabs-scroll">
              <div v-for="tab in tabs" :key="tab.request.id" class="request-tab" :class="{ active: activeTabId === tab.request.id }">
                <button class="tab-main" @click="activeTabId = tab.request.id">
                  <span class="method-mini" :class="tab.request.method.toLowerCase()">{{ tab.request.method === 'DELETE' ? 'DEL' : tab.request.method }}</span>
                  <span>{{ tab.request.name || '未命名请求' }}</span>
                  <i v-if="tab.savedSnapshot !== snapshotRequest(tab.request)" class="tab-unsaved"></i>
                </button>
                <button class="tab-close" title="关闭标签" @click="closeTab(tab.request.id)"><AppIcon name="close" :size="13" /></button>
              </div>
            </div>
            <button class="new-tab" title="新建请求" @click="newRequest()"><AppIcon name="plus" :size="17" /></button>
          </div>

          <template v-if="currentTab">
            <RequestEditor
              v-model="activeRequest"
              :sending="currentTab.sending"
              :dirty="isDirty"
              :collection-name="currentCollectionName"
              @send="sendCurrent"
              @save="saveCurrent"
            />
            <ResponsePanel :response="activeResponse" :error="activeError" :sending="activeSending" />
          </template>
          <div v-else class="welcome-workspace">
            <div class="welcome-symbol"><AppIcon name="send" :size="36" /></div>
            <h1>从一个请求开始</h1>
            <p>构建、发送并调试你的 API，所有数据都留在本机。</p>
            <button class="primary-button" @click="newRequest()"><AppIcon name="plus" :size="16" /> 新建请求</button>
          </div>
        </main>
      </div>
    </template>

    <NameModal
      v-if="collectionModal"
      :title="collectionModal.id ? '重命名集合' : '新建集合'"
      :initial-value="collectionModal.name"
      @close="collectionModal = null"
      @confirm="submitCollection"
    />
    <SaveRequestModal v-if="showSaveRequest && currentTab" :request="currentTab.request" :collections="collections" @close="showSaveRequest = false" @save="persistRequest" />
    <EnvironmentModal v-if="showEnvironment" :environments="environments" :active-id="activeEnvironmentId" @close="showEnvironment = false" @changed="refresh" />
    <SettingsModal v-if="showSettings" :settings="settings" @close="showSettings = false" @save="saveSettings" />
    <ConfirmDialog
      v-if="confirmState"
      :title="confirmState.title"
      :message="confirmState.message"
      :confirm-text="confirmState.confirmText"
      :danger="confirmState.danger"
      @close="confirmState = null"
      @confirm="runConfirm"
    />
    <Transition name="toast"><div v-if="toast" class="toast-message"><AppIcon name="check" :size="15" />{{ toast }}</div></Transition>
  </div>
</template>

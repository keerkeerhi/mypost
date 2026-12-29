<script setup lang="ts">
import { onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import type { RequestSettings } from "../types";
import AppIcon from "./AppIcon.vue";

const props = defineProps<{ settings: RequestSettings }>();
const emit = defineEmits<{ close: []; save: [settings: RequestSettings] }>();
const local = ref({ ...props.settings });
const version = ref("");
const checking = ref(false);
const updateMessage = ref("");
const pendingUpdate = ref<Update | null>(null);
const installing = ref(false);
const isTauri = Boolean(window.__TAURI_INTERNALS__);

onMounted(async () => { if (isTauri) version.value = await getVersion(); });
async function checkUpdate(): Promise<void> {
  if (!isTauri) { updateMessage.value = "自动更新仅在桌面应用中可用"; return; }
  checking.value = true;
  updateMessage.value = "";
  try {
    pendingUpdate.value = await check();
    updateMessage.value = pendingUpdate.value ? `发现新版本 ${pendingUpdate.value.version}` : "当前已是最新版本";
  } catch (reason) { updateMessage.value = `检查失败：${String(reason)}`; } finally { checking.value = false; }
}
async function installUpdate(): Promise<void> {
  if (!pendingUpdate.value) return;
  installing.value = true;
  try { await pendingUpdate.value.downloadAndInstall(); await relaunch(); }
  catch (reason) { updateMessage.value = `更新失败：${String(reason)}`; installing.value = false; }
}
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="emit('close')">
    <div class="modal-card settings-modal">
      <div class="modal-header"><h3>设置</h3><button class="icon-button" @click="emit('close')"><AppIcon name="close" :size="18" /></button></div>
      <div class="modal-body settings-body">
        <section><h4>请求</h4>
          <label class="field-label">请求超时时间
            <div class="input-suffix"><input v-model.number="local.timeoutMs" type="number" min="1000" max="300000" step="1000" /><span>毫秒</span></div>
            <small>可设置 1,000 到 300,000 毫秒</small>
          </label>
          <label class="settings-toggle"><span><strong>验证 SSL 证书</strong><small>关闭后允许调试使用自签名证书的服务</small></span><input v-model="local.verifyTls" type="checkbox" /></label>
        </section>
        <section><h4>关于 Mypost</h4>
          <div class="about-row"><div class="about-logo"><AppIcon name="logo" :size="24" /></div><div><strong>Mypost {{ version || '浏览器预览' }}</strong><span>本地优先的 API 调试工具</span></div></div>
          <div class="update-row"><button class="secondary-button" :disabled="checking || installing" @click="checkUpdate"><AppIcon name="refresh" :size="14" :class="{ spinning: checking }" /> {{ checking ? '检查中…' : '检查更新' }}</button><span v-if="updateMessage">{{ updateMessage }}</span></div>
          <button v-if="pendingUpdate" class="primary-button update-install" :disabled="installing" @click="installUpdate">{{ installing ? '正在下载并安装…' : '下载并安装更新' }}</button>
        </section>
      </div>
      <div class="modal-footer"><button class="secondary-button" @click="emit('close')">取消</button><button class="primary-button" @click="emit('save', local)">保存设置</button></div>
    </div>
  </div>
</template>

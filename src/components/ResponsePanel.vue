<script setup lang="ts">
import { computed, ref, watch } from "vue";
import type { HttpResponse } from "../types";
import { copyText, downloadBase64, formatBytes, formatDuration } from "../utils";
import AppIcon from "./AppIcon.vue";

const props = defineProps<{ response: HttpResponse | null; error: string; sending: boolean }>();
const activeTab = ref<"body" | "headers" | "cookies">("body");
const pretty = ref(true);
const wrap = ref(true);
const copied = ref(false);

watch(() => props.response, () => {
  activeTab.value = "body";
  copied.value = false;
});

const displayBody = computed(() => {
  if (!props.response) return "";
  if (!pretty.value) return props.response.body;
  try { return JSON.stringify(JSON.parse(props.response.body), null, 2); } catch { return props.response.body; }
});
const isJson = computed(() => Boolean(props.response?.contentType.includes("json")));
const isImage = computed(() => Boolean(props.response?.contentType.startsWith("image/") && !props.response.contentType.includes("svg")));
const imageUrl = computed(() => props.response ? `data:${props.response.contentType};base64,${props.response.bodyBase64}` : "");
const cookies = computed(() => props.response?.headers.filter((header) => header.key.toLowerCase() === "set-cookie") || []);
const statusClass = computed(() => {
  if (!props.response) return "";
  if (props.response.status < 300) return "success";
  if (props.response.status < 500) return "warning";
  return "failure";
});

async function copyResponse(): Promise<void> {
  if (!props.response) return;
  await copyText(props.response.body);
  copied.value = true;
  setTimeout(() => { copied.value = false; }, 1500);
}

function saveResponse(): void {
  if (!props.response) return;
  const extension = isJson.value ? "json" : props.response.contentType.split("/")[1]?.split(";")[0] || "txt";
  downloadBase64(props.response.bodyBase64, props.response.contentType, `mypost-response.${extension}`);
}
</script>

<template>
  <section class="response-panel">
    <div v-if="response" class="response-summary">
      <div class="response-tabs">
        <button :class="{ active: activeTab === 'body' }" @click="activeTab = 'body'">响应体</button>
        <button :class="{ active: activeTab === 'headers' }" @click="activeTab = 'headers'">响应头 <span>{{ response.headers.length }}</span></button>
        <button :class="{ active: activeTab === 'cookies' }" @click="activeTab = 'cookies'">Cookies <span>{{ cookies.length }}</span></button>
      </div>
      <div class="response-meta">
        <span class="status-pill" :class="statusClass">{{ response.status }} {{ response.statusText }}</span>
        <span class="meta-time">{{ formatDuration(response.durationMs) }}</span>
        <span>{{ formatBytes(response.size) }}</span>
      </div>
    </div>
    <div v-else class="response-heading">
      <span>响应</span>
      <span v-if="sending" class="sending-label"><i></i> 正在发送请求</span>
    </div>

    <div v-if="sending" class="response-loading">
      <div class="loading-orbit"><AppIcon name="send" :size="24" /></div>
      <strong>正在等待服务器响应</strong>
      <span>已建立请求，正在接收数据…</span>
      <div class="loading-lines"><i></i><i></i><i></i><i></i></div>
    </div>

    <div v-else-if="error" class="response-empty response-error">
      <div class="empty-icon error-icon"><AppIcon name="info" :size="28" /></div>
      <strong>请求未能完成</strong>
      <p>{{ error }}</p>
      <span>请检查 URL、网络连接、证书和超时设置</span>
    </div>

    <div v-else-if="!response" class="response-empty">
      <div class="response-illustration">
        <div class="mini-request"><span>GET</span><i></i></div>
        <div class="illustration-arrow">→</div>
        <div class="mini-response"><i></i><i></i><i></i></div>
      </div>
      <strong>准备好后就发送请求</strong>
      <p>输入 URL 并点击发送，响应会显示在这里</p>
      <span class="shortcut-hint"><kbd>⌘</kbd><span>+</span><kbd>Enter</kbd> 快速发送</span>
    </div>

    <template v-else>
      <div v-if="activeTab === 'body'" class="response-content">
        <div class="response-tools">
          <div v-if="response.isText && isJson" class="segmented small">
            <button :class="{ active: pretty }" @click="pretty = true">美化</button>
            <button :class="{ active: !pretty }" @click="pretty = false">原始</button>
          </div>
          <span v-else class="content-type">{{ response.contentType || "未知类型" }}</span>
          <label v-if="response.isText" class="wrap-toggle"><input v-model="wrap" type="checkbox" /> 自动换行</label>
          <div class="tool-spacer"></div>
          <button class="text-tool" @click="saveResponse"><AppIcon name="download" :size="15" /> 保存</button>
          <button v-if="response.isText" class="text-tool" @click="copyResponse"><AppIcon :name="copied ? 'check' : 'copy'" :size="15" /> {{ copied ? "已复制" : "复制" }}</button>
        </div>
        <div v-if="isImage" class="image-response"><img :src="imageUrl" alt="接口图片响应" /></div>
        <div v-else-if="!response.isText" class="binary-response">
          <AppIcon name="download" :size="30" />
          <strong>二进制响应</strong>
          <span>{{ response.contentType || "未知文件类型" }} · {{ formatBytes(response.size) }}</span>
          <button class="secondary-button" @click="saveResponse">下载文件</button>
        </div>
        <pre v-else class="response-code" :class="{ 'no-wrap': !wrap }"><code>{{ displayBody || "响应内容为空" }}</code></pre>
      </div>
      <div v-else-if="activeTab === 'headers'" class="response-table-wrap">
        <table class="response-table">
          <thead><tr><th>响应头</th><th>值</th></tr></thead>
          <tbody><tr v-for="header in response.headers" :key="header.id"><td>{{ header.key }}</td><td>{{ header.value }}</td></tr></tbody>
        </table>
      </div>
      <div v-else class="response-table-wrap">
        <div v-if="!cookies.length" class="small-empty">服务器未返回 Cookie</div>
        <table v-else class="response-table">
          <thead><tr><th>Set-Cookie</th><th>值</th></tr></thead>
          <tbody><tr v-for="cookie in cookies" :key="cookie.id"><td>{{ cookie.value.split('=')[0] }}</td><td>{{ cookie.value }}</td></tr></tbody>
        </table>
      </div>
    </template>
  </section>
</template>

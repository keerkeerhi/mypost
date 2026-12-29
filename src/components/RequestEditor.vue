<script setup lang="ts">
import { computed, ref } from "vue";
import type { BodyType, KeyValue, RequestData } from "../types";
import { formRows } from "../utils";
import AppIcon from "./AppIcon.vue";
import KeyValueTable from "./KeyValueTable.vue";

const request = defineModel<RequestData>({ required: true });
const props = defineProps<{ sending: boolean; dirty: boolean; collectionName: string }>();
const emit = defineEmits<{ send: []; save: [] }>();
const activeTab = ref<"params" | "headers" | "auth" | "body">("params");
const methods = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
const bodyTypes: { value: BodyType; label: string }[] = [
  { value: "none", label: "无" },
  { value: "json", label: "JSON" },
  { value: "form", label: "x-www-form-urlencoded" },
  { value: "form-data", label: "form-data" },
  { value: "text", label: "Text" },
  { value: "xml", label: "XML" },
  { value: "raw", label: "Raw" },
];
const paramCount = computed(() => request.value.params.filter((item) => item.enabled && item.key).length);
const headerCount = computed(() => request.value.headers.filter((item) => item.enabled && item.key).length);
const formModel = computed<KeyValue[]>({
  get: () => formRows(request.value.body),
  set: (rows) => { request.value.body = JSON.stringify(rows); },
});
const placeholder = computed(() => props.collectionName ? `${props.collectionName} / ${request.value.name}` : "未保存的请求");

function prettifyBody(): void {
  try { request.value.body = JSON.stringify(JSON.parse(request.value.body), null, 2); } catch { /* keep invalid JSON editable */ }
}
</script>

<template>
  <section class="request-editor">
    <div class="request-name-row">
      <input v-model="request.name" class="request-name" :placeholder="placeholder" aria-label="请求名称" />
      <span v-if="dirty" class="unsaved-label"><i></i> 未保存</span>
      <button class="save-button" title="保存请求 (⌘S)" @click="emit('save')"><AppIcon name="save" :size="15" /> 保存</button>
    </div>
    <div class="url-row">
      <div class="method-select" :class="request.method.toLowerCase()">
        <select v-model="request.method" aria-label="请求方法">
          <option v-for="method in methods" :key="method" :value="method">{{ method }}</option>
        </select>
        <AppIcon name="chevron" :size="11" />
      </div>
      <div class="url-input-wrap">
        <input
          v-model="request.url"
          class="url-input"
          placeholder="输入 URL，例如 https://api.example.com/users"
          spellcheck="false"
          @keydown.meta.enter.prevent="emit('send')"
          @keydown.ctrl.enter.prevent="emit('send')"
        />
      </div>
      <button class="send-button" :disabled="sending || !request.url.trim()" @click="emit('send')">
        <AppIcon :name="sending ? 'refresh' : 'send'" :size="16" :class="{ spinning: sending }" />
        {{ sending ? '发送中' : '发送' }}
      </button>
    </div>

    <div class="request-tabs">
      <button :class="{ active: activeTab === 'params' }" @click="activeTab = 'params'">查询参数 <span v-if="paramCount">{{ paramCount }}</span></button>
      <button :class="{ active: activeTab === 'headers' }" @click="activeTab = 'headers'">请求头 <span v-if="headerCount">{{ headerCount }}</span></button>
      <button :class="{ active: activeTab === 'auth' }" @click="activeTab = 'auth'">认证 <i v-if="request.authType !== 'none'" class="tab-dot"></i></button>
      <button :class="{ active: activeTab === 'body' }" @click="activeTab = 'body'">请求体 <i v-if="request.bodyType !== 'none'" class="tab-dot"></i></button>
    </div>

    <div class="request-options">
      <template v-if="activeTab === 'params'">
        <div class="option-description">参数会附加到请求 URL 的查询字符串中</div>
        <KeyValueTable v-model="request.params" key-placeholder="参数名" value-placeholder="参数值" />
      </template>
      <template v-else-if="activeTab === 'headers'">
        <div class="option-description">为这次请求设置 HTTP 请求头</div>
        <KeyValueTable v-model="request.headers" key-placeholder="Header" value-placeholder="Value" />
      </template>
      <template v-else-if="activeTab === 'auth'">
        <div class="auth-layout">
          <div class="auth-types">
            <button :class="{ active: request.authType === 'none' }" @click="request.authType = 'none'"><span>不认证</span><AppIcon v-if="request.authType === 'none'" name="check" :size="14" /></button>
            <button :class="{ active: request.authType === 'bearer' }" @click="request.authType = 'bearer'"><span>Bearer Token</span><AppIcon v-if="request.authType === 'bearer'" name="check" :size="14" /></button>
            <button :class="{ active: request.authType === 'basic' }" @click="request.authType = 'basic'"><span>Basic Auth</span><AppIcon v-if="request.authType === 'basic'" name="check" :size="14" /></button>
          </div>
          <div class="auth-fields">
            <div v-if="request.authType === 'none'" class="auth-empty"><AppIcon name="lock" :size="24" /><span>此请求不会自动添加认证信息</span></div>
            <label v-else-if="request.authType === 'bearer'" class="field-label">Token<input v-model="request.authToken" type="password" placeholder="输入 Bearer Token" spellcheck="false" /></label>
            <template v-else>
              <label class="field-label">用户名<input v-model="request.authUsername" placeholder="用户名" autocomplete="off" /></label>
              <label class="field-label">密码<input v-model="request.authPassword" type="password" placeholder="密码" autocomplete="new-password" /></label>
            </template>
          </div>
        </div>
      </template>
      <template v-else>
        <div class="body-type-row">
          <label v-for="type in bodyTypes" :key="type.value" :class="{ active: request.bodyType === type.value }">
            <input v-model="request.bodyType" type="radio" :value="type.value" />
            <span class="radio-dot"></span>{{ type.label }}
          </label>
        </div>
        <div v-if="request.bodyType === 'none'" class="body-empty">此请求不包含请求体</div>
        <template v-else-if="request.bodyType === 'form' || request.bodyType === 'form-data'">
          <div class="option-description">{{ request.bodyType === 'form-data' ? 'multipart/form-data 文本字段' : '使用 URL 编码的表单字段' }}</div>
          <KeyValueTable v-model="formModel" key-placeholder="字段名" value-placeholder="字段值" />
        </template>
        <div v-else class="body-editor-wrap">
          <div class="body-editor-tools">
            <span>{{ bodyTypes.find((type) => type.value === request.bodyType)?.label }}</span>
            <button v-if="request.bodyType === 'json'" @click="prettifyBody"><AppIcon name="code" :size="14" /> 美化 JSON</button>
          </div>
          <textarea
            v-model="request.body"
            class="body-editor"
            :placeholder="request.bodyType === 'json' ? '{\n  &quot;key&quot;: &quot;value&quot;\n}' : '输入请求体内容'"
            spellcheck="false"
          ></textarea>
        </div>
      </template>
    </div>
  </section>
</template>

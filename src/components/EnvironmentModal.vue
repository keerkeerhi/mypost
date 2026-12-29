<script setup lang="ts">
import { ref, watch } from "vue";
import { deleteEnvironment, saveEnvironment, setActiveEnvironment } from "../data";
import type { Environment } from "../types";
import { clone, uid } from "../utils";
import AppIcon from "./AppIcon.vue";
import KeyValueTable from "./KeyValueTable.vue";

const props = defineProps<{ environments: Environment[]; activeId: string }>();
const emit = defineEmits<{ close: []; changed: [] }>();
const items = ref<Environment[]>(clone(props.environments));
const selectedId = ref(props.activeId || props.environments[0]?.id || "");
const selected = ref<Environment | null>(clone(items.value.find((item) => item.id === selectedId.value) || null));
const saving = ref(false);
const error = ref("");
const activeId = ref(props.activeId);
const variableSyntax = "{{变量名}}";

watch(selectedId, (id) => { selected.value = clone(items.value.find((item) => item.id === id) || null); error.value = ""; });

function addEnvironment(): void {
  const environment: Environment = { id: uid("environment"), name: "新环境", variables: [{ id: uid("variable"), key: "", value: "", enabled: true, secret: false }] };
  items.value.push(environment);
  selectedId.value = environment.id;
}

async function save(): Promise<void> {
  if (!selected.value || !selected.value.name.trim()) return;
  saving.value = true;
  error.value = "";
  try {
    const id = await saveEnvironment(selected.value);
    selected.value.id = id;
    selectedId.value = id;
    emit("changed");
  } catch (reason) { error.value = String(reason); } finally { saving.value = false; }
}

async function activate(): Promise<void> {
  if (!selected.value) return;
  await save();
  if (error.value) return;
  await setActiveEnvironment(selected.value.id);
  activeId.value = selected.value.id;
  emit("changed");
}

async function remove(): Promise<void> {
  if (!selected.value) return;
  saving.value = true;
  try {
    await deleteEnvironment(selected.value.id);
    items.value = items.value.filter((item) => item.id !== selected.value?.id);
    selectedId.value = items.value[0]?.id || "";
    emit("changed");
  } catch (reason) { error.value = String(reason); } finally { saving.value = false; }
}
</script>

<template>
  <div class="modal-backdrop" @mousedown.self="emit('close')">
    <div class="modal-card environment-modal">
      <div class="modal-header"><div><h3>环境管理</h3><p>使用 <code>{{ variableSyntax }}</code> 在请求中引用环境变量</p></div><button class="icon-button" @click="emit('close')"><AppIcon name="close" :size="18" /></button></div>
      <div class="environment-layout">
        <aside class="environment-list">
          <button class="new-environment" @click="addEnvironment"><AppIcon name="plus" :size="15" /> 新建环境</button>
          <button v-for="item in items" :key="item.id" :class="{ active: selectedId === item.id }" @click="selectedId = item.id">
            <AppIcon name="environment" :size="15" /><span>{{ item.name }}</span><i v-if="activeId === item.id" title="当前环境"></i>
          </button>
          <div v-if="!items.length" class="environment-list-empty">暂无环境</div>
        </aside>
        <div v-if="selected" class="environment-editor">
          <div class="environment-name-row">
            <input v-model="selected.name" class="environment-name" placeholder="环境名称" />
            <button class="text-button" :disabled="activeId === selected.id" @click="activate">{{ activeId === selected.id ? '当前环境' : '设为当前' }}</button>
          </div>
          <div class="variable-head"><span>变量</span><span>勾选“保密”可隐藏变量值</span></div>
          <KeyValueTable v-model="selected.variables" key-placeholder="变量名，例如 base_url" value-placeholder="变量值" secrets />
          <div v-if="error" class="inline-error">{{ error }}</div>
          <div class="environment-footer"><button class="text-button danger-text" @click="remove"><AppIcon name="trash" :size="14" /> 删除环境</button><button class="primary-button" :disabled="saving || !selected.name.trim()" @click="save">{{ saving ? '保存中…' : '保存环境' }}</button></div>
        </div>
        <div v-else class="environment-editor environment-empty"><AppIcon name="environment" :size="30" /><span>新建或选择一个环境</span></div>
      </div>
    </div>
  </div>
</template>

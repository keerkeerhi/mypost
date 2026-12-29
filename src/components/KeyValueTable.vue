<script setup lang="ts">
import { computed } from "vue";
import type { KeyValue } from "../types";
import { emptyRow } from "../utils";
import AppIcon from "./AppIcon.vue";

const rows = defineModel<KeyValue[]>({ required: true });
withDefaults(defineProps<{
  keyPlaceholder?: string;
  valuePlaceholder?: string;
  secrets?: boolean;
}>(), { keyPlaceholder: "参数名", valuePlaceholder: "参数值", secrets: false });

const draftRow = emptyRow();
const displayRows = computed(() => {
  const last = rows.value[rows.value.length - 1];
  return last && !last.key && !last.value ? rows.value : [...rows.value, draftRow];
});

function update(row: KeyValue, field: "key" | "value", value: string): void {
  row[field] = value;
  if (!rows.value.some((item) => item.id === row.id)) rows.value.push(row);
  const last = rows.value[rows.value.length - 1];
  if (last === row && (row.key || row.value)) rows.value.push(emptyRow());
}

function remove(row: KeyValue): void {
  const index = rows.value.findIndex((item) => item.id === row.id);
  if (index >= 0) rows.value.splice(index, 1);
  else { row.key = ""; row.value = ""; }
  if (!rows.value.length) rows.value.push(emptyRow());
}
</script>

<template>
  <div class="kv-table">
    <div class="kv-head">
      <span class="kv-check"></span>
      <span>参数名</span>
      <span>参数值</span>
      <span class="kv-actions"></span>
    </div>
    <div v-for="row in displayRows" :key="row.id" class="kv-row" :class="{ disabled: !row.enabled }">
      <label class="kv-check checkbox" :title="row.enabled ? '停用' : '启用'">
        <input v-model="row.enabled" type="checkbox" />
        <span><AppIcon name="check" :size="12" /></span>
      </label>
      <input
        class="kv-input"
        :value="row.key"
        :placeholder="keyPlaceholder"
        spellcheck="false"
        @input="update(row, 'key', ($event.target as HTMLInputElement).value)"
      />
      <div class="kv-value-wrap">
        <input
          class="kv-input"
          :value="row.value"
          :type="secrets && row.secret ? 'password' : 'text'"
          :placeholder="valuePlaceholder"
          spellcheck="false"
          @input="update(row, 'value', ($event.target as HTMLInputElement).value)"
        />
        <button v-if="secrets" class="row-icon secret-toggle" type="button" title="显示或隐藏值" @click="row.secret = !row.secret">
          <AppIcon :name="row.secret ? 'lock' : 'eye'" :size="14" />
        </button>
      </div>
      <div class="kv-actions">
        <button class="row-icon" type="button" title="删除此行" @click="remove(row)"><AppIcon name="trash" :size="14" /></button>
      </div>
    </div>
  </div>
</template>

import { invoke } from "@tauri-apps/api/core";
import type { Collection, Environment, HistoryItem, RequestData, Snapshot } from "./types";
import { clone, uid } from "./utils";

const STORAGE_KEY = "mypost-browser-snapshot-v1";
const isTauri = () => typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);

function browserSnapshot(): Snapshot {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved) {
    try { return JSON.parse(saved) as Snapshot; } catch { /* use a fresh workspace */ }
  }
  return {
    collections: [{
      id: "collection-getting-started",
      name: "我的集合",
      requests: [{
        id: "request-welcome",
        collectionId: "collection-getting-started",
        name: "示例请求",
        method: "GET",
        url: "{{base_url}}/get",
        params: [{ id: "param-welcome", key: "source", value: "mypost", enabled: true }],
        headers: [{ id: "header-welcome", key: "Accept", value: "application/json", enabled: true }],
        bodyType: "none",
        body: "",
        authType: "none",
        authToken: "",
        authUsername: "",
        authPassword: "",
      }],
    }],
    environments: [{
      id: "env-local",
      name: "本地环境",
      variables: [{ id: "var-host", key: "base_url", value: "https://postman-echo.com", enabled: true, secret: false }],
    }],
    activeEnvironmentId: "env-local",
    history: [],
  };
}

function writeBrowser(snapshot: Snapshot): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(snapshot));
}

export async function loadSnapshot(): Promise<Snapshot> {
  return isTauri() ? invoke<Snapshot>("load_snapshot") : browserSnapshot();
}

export async function saveCollection(id: string | null, name: string): Promise<string> {
  if (isTauri()) return invoke<string>("save_collection", { input: { id, name } });
  const snapshot = browserSnapshot();
  const collectionId = id || uid("collection");
  const existing = snapshot.collections.find((item) => item.id === collectionId);
  if (existing) existing.name = name.trim();
  else snapshot.collections.push({ id: collectionId, name: name.trim(), requests: [] });
  writeBrowser(snapshot);
  return collectionId;
}

export async function deleteCollection(id: string): Promise<void> {
  if (isTauri()) return invoke("delete_collection", { id });
  const snapshot = browserSnapshot();
  snapshot.collections = snapshot.collections.filter((item) => item.id !== id);
  writeBrowser(snapshot);
}

export async function saveRequest(request: RequestData): Promise<string> {
  if (isTauri()) return invoke<string>("save_request", { request });
  const snapshot = browserSnapshot();
  snapshot.collections.forEach((collection: Collection) => {
    collection.requests = collection.requests.filter((item) => item.id !== request.id);
  });
  const collection = snapshot.collections.find((item) => item.id === request.collectionId);
  if (!collection) throw new Error("请求所属的集合不存在");
  collection.requests.push(clone(request));
  writeBrowser(snapshot);
  return request.id;
}

export async function deleteRequest(id: string): Promise<void> {
  if (isTauri()) return invoke("delete_request", { id });
  const snapshot = browserSnapshot();
  snapshot.collections.forEach((collection) => {
    collection.requests = collection.requests.filter((item) => item.id !== id);
  });
  writeBrowser(snapshot);
}

export async function saveEnvironment(environment: Environment): Promise<string> {
  if (isTauri()) return invoke<string>("save_environment", { environment });
  const snapshot = browserSnapshot();
  const id = environment.id || uid("environment");
  const index = snapshot.environments.findIndex((item) => item.id === id);
  if (index >= 0) snapshot.environments[index] = clone({ ...environment, id });
  else snapshot.environments.push(clone({ ...environment, id }));
  writeBrowser(snapshot);
  return id;
}

export async function deleteEnvironment(id: string): Promise<void> {
  if (isTauri()) return invoke("delete_environment", { id });
  const snapshot = browserSnapshot();
  snapshot.environments = snapshot.environments.filter((item) => item.id !== id);
  if (snapshot.activeEnvironmentId === id) snapshot.activeEnvironmentId = snapshot.environments[0]?.id || "";
  writeBrowser(snapshot);
}

export async function setActiveEnvironment(id: string): Promise<void> {
  if (isTauri()) return invoke("set_active_environment", { id });
  const snapshot = browserSnapshot();
  snapshot.activeEnvironmentId = id;
  writeBrowser(snapshot);
}

export async function recordHistory(item: HistoryItem): Promise<void> {
  if (isTauri()) return invoke("record_history", { item });
  const snapshot = browserSnapshot();
  snapshot.history.unshift(clone(item));
  snapshot.history = snapshot.history.slice(0, 200);
  writeBrowser(snapshot);
}

export async function deleteHistory(id: string): Promise<void> {
  if (isTauri()) return invoke("delete_history", { id });
  const snapshot = browserSnapshot();
  snapshot.history = snapshot.history.filter((item) => item.id !== id);
  writeBrowser(snapshot);
}

export async function clearHistory(): Promise<void> {
  if (isTauri()) return invoke("clear_history");
  const snapshot = browserSnapshot();
  snapshot.history = [];
  writeBrowser(snapshot);
}

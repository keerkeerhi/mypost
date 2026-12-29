import { invoke } from "@tauri-apps/api/core";
import type { Environment, HttpResponse, KeyValue, RequestData, RequestSettings } from "./types";
import { clone, formRows } from "./utils";

export function resolveVariables(value: string, environment?: Environment): string {
  if (!environment) return value;
  return value.replace(/\{\{\s*([\w.-]+)\s*\}\}/g, (match, key: string) => {
    const variable = environment.variables.find((item) => item.enabled && item.key === key);
    return variable ? variable.value : match;
  });
}

function resolvedRequest(request: RequestData, environment?: Environment): RequestData {
  const resolve = (value: string) => resolveVariables(value, environment);
  const resolveRows = (rows: KeyValue[]) => rows.map((row) => ({ ...row, key: resolve(row.key), value: resolve(row.value) }));
  return {
    ...clone(request),
    url: resolve(request.url),
    params: resolveRows(request.params),
    headers: resolveRows(request.headers),
    body: request.bodyType === "form" || request.bodyType === "form-data"
      ? JSON.stringify(resolveRows(formRows(request.body)))
      : resolve(request.body),
    authToken: resolve(request.authToken),
    authUsername: resolve(request.authUsername),
    authPassword: resolve(request.authPassword),
  };
}

function arrayBufferToBase64(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let result = "";
  for (let offset = 0; offset < bytes.length; offset += 32768) {
    result += String.fromCharCode(...bytes.subarray(offset, offset + 32768));
  }
  return btoa(result);
}

async function browserSend(request: RequestData, settings: RequestSettings): Promise<HttpResponse> {
  const url = new URL(request.url);
  request.params.filter((item) => item.enabled && item.key).forEach((item) => url.searchParams.append(item.key, item.value));
  const headers = new Headers();
  request.headers.filter((item) => item.enabled && item.key).forEach((item) => headers.set(item.key, item.value));
  if (request.authType === "bearer" && request.authToken) headers.set("Authorization", `Bearer ${request.authToken}`);
  if (request.authType === "basic") headers.set("Authorization", `Basic ${btoa(`${request.authUsername}:${request.authPassword}`)}`);
  let body: BodyInit | undefined;
  if (["json", "xml", "text", "raw"].includes(request.bodyType)) {
    body = request.body;
    if (!headers.has("Content-Type")) {
      const types = { json: "application/json", xml: "application/xml", text: "text/plain; charset=utf-8", raw: "application/octet-stream" };
      headers.set("Content-Type", types[request.bodyType as keyof typeof types]);
    }
  } else if (request.bodyType === "form") {
    const params = new URLSearchParams();
    formRows(request.body).filter((item) => item.enabled && item.key).forEach((item) => params.append(item.key, item.value));
    body = params;
  } else if (request.bodyType === "form-data") {
    const form = new FormData();
    formRows(request.body).filter((item) => item.enabled && item.key).forEach((item) => form.append(item.key, item.value));
    body = form;
  }
  const started = performance.now();
  const response = await fetch(url, {
    method: request.method,
    headers,
    body: request.method === "GET" || request.method === "HEAD" ? undefined : body,
    signal: AbortSignal.timeout(settings.timeoutMs),
    redirect: "follow",
  });
  const buffer = await response.arrayBuffer();
  const contentType = response.headers.get("content-type") || "";
  const isText = contentType.startsWith("text/") || /json|xml|javascript|svg|x-www-form-urlencoded/.test(contentType) || !contentType;
  return {
    status: response.status,
    statusText: response.statusText,
    headers: Array.from(response.headers.entries()).map(([key, value]) => ({ id: key, key, value, enabled: true })),
    body: isText ? new TextDecoder().decode(buffer) : "",
    bodyBase64: arrayBufferToBase64(buffer),
    contentType,
    isText,
    durationMs: Math.round(performance.now() - started),
    size: buffer.byteLength,
    url: response.url,
  };
}

export async function sendRequest(
  original: RequestData,
  environment: Environment | undefined,
  settings: RequestSettings,
): Promise<{ response: HttpResponse; request: RequestData }> {
  const request = resolvedRequest(original, environment);
  if (window.__TAURI_INTERNALS__) {
    const response = await invoke<HttpResponse>("send_http", {
      request,
      timeoutMs: settings.timeoutMs,
      verifyTls: settings.verifyTls,
    });
    return { response, request };
  }
  return { response: await browserSend(request, settings), request };
}

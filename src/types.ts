export type HttpMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS";
export type BodyType = "none" | "json" | "form" | "form-data" | "text" | "xml" | "raw";
export type AuthType = "none" | "bearer" | "basic";

export interface KeyValue {
  id: string;
  key: string;
  value: string;
  enabled: boolean;
  secret?: boolean;
}

export interface RequestData {
  id: string;
  collectionId: string;
  name: string;
  method: HttpMethod;
  url: string;
  params: KeyValue[];
  headers: KeyValue[];
  bodyType: BodyType;
  body: string;
  authType: AuthType;
  authToken: string;
  authUsername: string;
  authPassword: string;
}

export interface Collection {
  id: string;
  name: string;
  requests: RequestData[];
}

export interface Environment {
  id: string;
  name: string;
  variables: KeyValue[];
}

export interface HistoryItem {
  id: string;
  requestName: string;
  method: HttpMethod;
  url: string;
  status: number | null;
  statusText: string;
  durationMs: number;
  size: number;
  request: RequestData;
  createdAt: string;
}

export interface Snapshot {
  collections: Collection[];
  environments: Environment[];
  activeEnvironmentId: string;
  history: HistoryItem[];
}

export interface HttpResponse {
  status: number;
  statusText: string;
  headers: KeyValue[];
  body: string;
  bodyBase64: string;
  contentType: string;
  isText: boolean;
  durationMs: number;
  size: number;
  url: string;
}

export interface RequestSettings {
  timeoutMs: number;
  verifyTls: boolean;
}

export interface RequestTab {
  request: RequestData;
  response: HttpResponse | null;
  error: string;
  sending: boolean;
  savedSnapshot: string;
}

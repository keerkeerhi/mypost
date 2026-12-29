import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const packageJson = JSON.parse(readFileSync(resolve(root, "package.json"), "utf8"));
const version = packageJson.version;
if (!/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/.test(version)) {
  throw new Error(`package.json 中的版本号无效：${version}`);
}

const tauriPath = resolve(root, "src-tauri/tauri.conf.json");
const tauriConfig = JSON.parse(readFileSync(tauriPath, "utf8"));
tauriConfig.version = version;
writeFileSync(tauriPath, `${JSON.stringify(tauriConfig, null, 2)}\n`);

const cargoPath = resolve(root, "src-tauri/Cargo.toml");
const cargo = readFileSync(cargoPath, "utf8");
const updatedCargo = cargo.replace(/^version = "[^"]+"/m, `version = "${version}"`);
if (updatedCargo === cargo && !cargo.includes(`version = "${version}"`)) {
  throw new Error("无法更新 src-tauri/Cargo.toml 的版本号");
}
writeFileSync(cargoPath, updatedCargo);
console.log(`已同步版本号：${version}`);

#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

BUMP="${1:-patch}"
PUSH=1
for argument in "$@"; do
  if [[ "$argument" == "--no-push" ]]; then PUSH=0; fi
done

if [[ -n "$(git status --porcelain)" ]]; then
  echo "发版前请先提交或暂存当前改动，保持工作区干净。" >&2
  exit 1
fi
if ! git remote get-url origin >/dev/null 2>&1; then
  echo "未配置 origin 远程仓库。" >&2
  exit 1
fi

case "$BUMP" in
  patch|minor|major) ;;
  v[0-9]*|[0-9]*) BUMP="${BUMP#v}" ;;
  *) echo "用法：npm run release -- [patch|minor|major|x.y.z] [--no-push]" >&2; exit 1 ;;
esac

npm version "$BUMP" --no-git-tag-version --allow-same-version
node scripts/sync-version.mjs
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
git diff --check

VERSION="$(node -p "require('./package.json').version")"
TAG="v$VERSION"
if git rev-parse "$TAG" >/dev/null 2>&1; then
  echo "标签 $TAG 已存在，请使用新的版本号。" >&2
  exit 1
fi

git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json
git commit -m "release: $TAG"
git tag -a "$TAG" -m "Mypost $TAG"

if [[ "$PUSH" -eq 1 ]]; then
  BRANCH="$(git branch --show-current)"
  if [[ -z "$BRANCH" ]]; then echo "当前处于 detached HEAD，无法推送分支。" >&2; exit 1; fi
  git push origin "$BRANCH"
  git push origin "$TAG"
  echo "已推送 $TAG，GitHub Actions 将开始构建并发布安装包。"
else
  echo "已创建 release 提交和 $TAG 标签（未推送）。"
  echo "确认后执行：git push origin HEAD && git push origin $TAG"
fi

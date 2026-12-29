param(
  [string]$Bump = "patch",
  [switch]$NoPush
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

function Invoke-Checked([scriptblock]$Command) {
  & $Command
  if ($LASTEXITCODE -ne 0) { throw "命令执行失败，退出码：$LASTEXITCODE" }
}

if (git status --porcelain) { throw "发版前请先提交或暂存当前改动，保持工作区干净。" }
Invoke-Checked { git remote get-url origin }
if ($Bump.StartsWith("v")) { $Bump = $Bump.Substring(1) }

Invoke-Checked { npm version $Bump --no-git-tag-version --allow-same-version }
Invoke-Checked { node scripts/sync-version.mjs }
Invoke-Checked { npm run build }
Invoke-Checked { cargo check --manifest-path src-tauri/Cargo.toml }
Invoke-Checked { git diff --check }

$Version = node -p "require('./package.json').version"
$Tag = "v$Version"
git rev-parse $Tag 2>$null | Out-Null
if ($LASTEXITCODE -eq 0) { throw "标签 $Tag 已存在，请使用新的版本号。" }

Invoke-Checked { git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock src-tauri/tauri.conf.json }
Invoke-Checked { git commit -m "release: $Tag" }
Invoke-Checked { git tag -a $Tag -m "Mypost $Tag" }

if (-not $NoPush) {
  $Branch = git branch --show-current
  if (-not $Branch) { throw "当前处于 detached HEAD，无法推送分支。" }
  Invoke-Checked { git push origin $Branch }
  Invoke-Checked { git push origin $Tag }
  Write-Host "已推送 $Tag，GitHub Actions 将开始构建并发布安装包。"
} else {
  Write-Host "已创建 release 提交和 $Tag 标签（未推送）。"
  Write-Host "确认后执行：git push origin HEAD; git push origin $Tag"
}

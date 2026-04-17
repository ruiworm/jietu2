# 项目进展文档

## 2026-04-17 任务：上传项目到 GitHub

### 1. 准备阶段
- [x] 环境检查：确认安装了 Git。
- [x] 项目检查：确认项目尚未初始化 Git 仓库。
- [x] 创建文档目录：已创建 `doc/` 目录。
- [x] 初始化 Git 仓库。

### 2. 本地仓库操作
- [x] 执行 `git init`。
- [x] 添加所有文件并提交（Initial commit `fe4a3b6`）。

### 3. 连接远程仓库
- [x] 远程仓库：`ruiworm/jietu2`。
- [x] 推送到 GitHub main。

### 4. 当前状态
- 远程分支：`main`（已同步 Initial commit）。
- 工作分支：`claude/continue-requirements-dlF9z`。

## 下一步（v0.1 MVP）

对照 README 路线图，v0.1 MVP 剩余工作：
- [ ] 系统托盘 + 全局快捷键 F1（`pikpin-app/src/runtime.rs` 已搭骨架，需真机验证）。
- [ ] 单显示器区域截图（`pikpin-capture` 已封装 xcap，需要 UI 联调）。
- [ ] 标注：矩形、箭头、画笔、橡皮擦、撤销/重做（`pikpin-annotate` 已有模型）。
- [ ] 复制到剪贴板 / 保存 PNG（`pikpin-app/src/export.rs` 已实现）。
- [ ] ESC 取消。

注：当前 Linux 沙箱缺少 GTK/Pango（`rfd` 依赖），`cargo check` 无法在此环境完成；
目标平台是 Windows / macOS，建议在对应平台进行构建与回归。

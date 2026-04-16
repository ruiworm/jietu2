# Pikpin

轻量跨平台桌面截图工具（Rust + egui）。

对标 PixPin / Snipaste，目标是最小的二进制和最流畅的体验。

## 功能路线图

### v0.1 MVP（当前）
- [x] Workspace 骨架
- [ ] 系统托盘 + 全局快捷键 F1
- [ ] 单显示器区域截图
- [ ] 标注：矩形、箭头、画笔、橡皮擦、撤销/重做
- [ ] 复制到剪贴板 / 保存 PNG
- [ ] ESC 取消

### v0.2
- [ ] 多显示器
- [ ] 窗口自动吸附（Win / Mac）
- [ ] Pin 贴图
- [ ] 标注补全：文字、序号、马赛克、模糊
- [ ] 设置面板

### v0.3
- [ ] 长截图（手动滚动 + NCC 拼接）
- [ ] 裁剪重选
- [ ] JPG/WebP 质量控制
- [ ] Mac 权限引导

### P3 规划中
- [ ] OCR
- [ ] 翻译
- [ ] 自动滚动长截图
- [ ] GIF 录制

## 构建

```bash
cargo build --release
```

可执行文件：`target/release/pikpin(.exe)`

## 架构

```
crates/
├── pikpin-app         # 二进制入口：托盘 / 快捷键 / 事件循环
├── pikpin-core        # 纯数据层：Rect / Annotation / Shot / Config
├── pikpin-capture     # 屏幕 + 窗口枚举（xcap 封装）
├── pikpin-annotate    # 标注模型 + 撤销栈 + 渲染
├── pikpin-ui          # egui 遮罩 + 工具栏 + 标注画布
└── pikpin-platform    # Win/Mac 平台抽象
```

## License

MIT

# notify — 悬浮通知弹窗

通过 HTTP API 接收 Markdown 内容，在桌面右上角弹出 Material Design 3 风格的通知浮窗。

## 功能

- **Markdown 渲染** — 标题、列表、引用、表格、代码块等
- **语法高亮** — Rust/Python/JS 等数百种语言（syntect + InspiredGitHub 主题）
- **Material Design 3** — Light/Dark 双主题，支持手动切换
- **自动高度** — 根据内容智能计算窗口高度
- **自动消失** — 默认 8 秒自动关闭，鼠标悬停暂停计时
- **可拖拽缩放** — 拖拽标题栏移动，右下角缩放
- **无白屏** — WebView 加载完成后窗口才出现

## 构建

```bash
# 依赖（Arch Linux）
sudo pacman -S rust gtk3 webkit2gtk-4.1 oniguruma

# 编译
cargo build --release

# 产物
cp target/release/notify notify_rust
```

## 用法

```bash
# 默认启动（端口 8080，超时 8s，主题 auto）
./notify_rust

# 自定义端口
./notify_rust 8081
./notify_rust --port=8081

# 自动消失时间
./notify_rust --timeout=3        # 3 秒
./notify_rust --timeout=0        # 不自动消失

# 主题
./notify_rust --theme=auto       # 跟随系统（默认）
./notify_rust --theme=light      # 强制明亮
./notify_rust --theme=dark       # 强制暗黑

# 组合
./notify_rust 8080 --timeout=5 --theme=dark

# 帮助
./notify_rust --help
```

## HTTP API

```bash
POST /api/notify
Content-Type: application/json

{
  "content": "# Hello\n**world**",
  "title": "可选标题"
}
```

响应：

```json
{"code": 0, "message": "ok"}
```

示例：

```bash
# 纯文本
curl -X POST http://localhost:8080/api/notify \
  -H 'Content-Type: application/json' \
  -d '{"content": "# 通知\\n**粗体** `代码`"}'

# 文件内容
jq -Rs '{content: .}' README.md | \
  curl -X POST -H 'Content-Type: application/json' -d @- http://localhost:8080/api/notify
```

## systemd 用户服务

```bash
# 安装
mkdir -p ~/.config/systemd/user
cp notify.service ~/.config/systemd/user/
systemctl --user daemon-reload

# 编辑路径
sed -i 's|%h/.local/bin/notify_rust|/path/to/notify_rust|' \
  ~/.config/systemd/user/notify.service

# 启动 & 自启
systemctl --user start notify
systemctl --user enable notify

# 日志
journalctl --user -u notify -f
```

## 技术栈

| 层 | 技术 |
|---|---|
| 窗口 | GTK3（无边框、置顶） |
| 渲染 | WebKit2GTK（WebView） |
| Markdown | pulldown-cmark 0.12 |
| 语法高亮 | syntect 5 + InspiredGitHub 主题 |
| HTTP | tiny_http 0.12 |
| 主题 | Material Design 3 Light/Dark |

## 架构

```
HTTP 请求 ──► tiny_http ──► pulldown-cmark ──► syntect ──► HTML
                │                                    │
            mpsc channel                          WebView
                │                                    │
            GTK 窗口 ◄──── JS scrollHeight ◄── WebKit
```

- HTTP 线程接收请求，渲染 Markdown → HTML
- 通过 mpsc channel 发送给主线程
- 主线程创建 GTK 窗口 + WebView
- WebView 加载 HTML，JS 获取 scrollHeight 后显示窗口
- 自动消失计时器启动，鼠标悬停暂停
